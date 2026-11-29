use super::*;
use crate::kv_pager::PAGE_POS as P;
mod host;
use host::Host;
use std::sync::atomic::Ordering;

type Engine = Inkling2Engine<Host>;
fn fixture(pages: usize, n4: usize) -> Engine {
    fixture_with_limit(pages, n4, 256 * P)
}
fn fixture_with_limit(pages: usize, n4: usize, limit: usize) -> Engine {
    let backend = Arc::new(Host::default());
    let cfg = Inkling2Config {
        mxfp8_start_layer: 0,
        hidden_size: 64,
        intermediate_size: 64,
        num_attention_heads: 1,
        num_key_value_heads: 1,
        head_dim: 4,
        vocab_size: 64,
        unpadded_vocab_size: 64,
        ..Default::default()
    };
    let z = DeviceBuf {
        id: 0,
        size_bytes: 0,
        offset_bytes: 0,
    };
    let dense = Inkling2DenseGpu {
        backend: backend.clone(),
        embed_bf16_host: vec![],
        embed_norm: z,
        final_norm: z,
        output_res_query: z,
        middle_cycle_cross_pass_queries: z,
        middle_cycle_cross_pass_kv_queries: z,
        unembed_fp8: Fp8MatrixGpu {
            n_rows: 0,
            k_cols: 0,
            data: z,
            row_scales: z,
            is_bf16: false,
        },
        layers: vec![],
    };
    let mut tide =
        TideExecutor::new(backend, cfg.clone(), Default::default(), n4, 17, 0, None).unwrap();
    tide.allocate_pools().unwrap();
    Inkling2Engine::new(cfg, dense, tide, limit, Some(pages), false).unwrap()
}
fn pool(e: &Engine) -> &crate::kv_pager::KvPool {
    &e.kv_pool.as_ref().unwrap().0
}
fn unchanged(e: &mut Engine, refuse: impl Fn(&mut Engine) -> bool) {
    let before = pool(e).ownership();
    let allocations = e.backend.ids.load(Ordering::Relaxed);
    let stats = (
        pool(e).pages_total(),
        e.tide.pool_slots(),
        e.backend.writes.load(Ordering::Relaxed),
    );
    assert!(refuse(e));
    assert_eq!(before.0.len(), pool(e).pages_free());
    assert_eq!(
        stats,
        (
            pool(e).pages_total(),
            e.tide.pool_slots(),
            e.backend.writes.load(Ordering::Relaxed)
        )
    );
    assert_eq!(before, pool(e).ownership());
    assert_eq!(allocations, e.backend.ids.load(Ordering::Relaxed));
}
fn floor_refusal(pinned: bool) {
    let mut e = fixture(1288, 256);
    e.add_lanes(1, 256 * P).unwrap();
    assert!(e.kv_reserve(1, P).unwrap());
    e.set_lane_pinned(1, pinned);
    e.configure_elastic_kv(1288, 2048);
    unique(&e);
    assert_eq!(pool(&e).pages_free(), 1280);
    assert_eq!(e.tide.pool_slots(), (256, 17));
    for _ in 0..2 {
        unchanged(&mut e, |e| !e.kv_reserve(0, 162 * P).unwrap());
    }
}
#[test]
fn floor_preserves_idle_neighbour() {
    floor_refusal(false)
}
#[test]
fn floor_preserves_pinned_neighbour() {
    floor_refusal(true)
}

fn unique(e: &Engine) {
    let (mut ids, lanes, _, _) = pool(e).ownership();
    for (local, global, draft) in lanes {
        ids.extend(local.into_iter().flatten().flatten());
        ids.extend(global.into_iter().flatten());
        ids.extend(draft.into_iter().flatten().flatten());
    }
    ids.sort_unstable();
    assert_eq!(ids, (0..pool(e).pages_total() as u32).collect::<Vec<_>>());
}
fn snapshot_bytes(e: &mut Engine, pos: usize) -> Vec<u8> {
    let mut snap = None;
    e.snapshot_state(pos, &mut snap).unwrap();
    let snap = snap.unwrap();
    let len = e
        .sconv_regions()
        .iter()
        .map(|b| b.size_bytes)
        .sum::<usize>()
        + pool(e)
            .snapshot_pages(e.active_lane, pos, snap.drafter_valid)
            .total_pages()
            * e.pool_page_bytes();
    let bytes = unsafe { e.backend.pinned_as_mut_slice(snap.host).unwrap()[..len].to_vec() };
    e.backend.free_pinned(snap.host).unwrap();
    bytes
}
fn populated_restore(global: bool, draft: bool, short: bool, victim: bool) {
    let extra_retained = usize::from(!global && !draft) * 5;
    let requested = 48 + usize::from(draft) * 5;
    let mut e = fixture(
        requested + extra_retained + (if victim { 0 } else { 8 }) - usize::from(short),
        256,
    );
    e.add_lanes(1, 256 * P).unwrap();
    e.select_lane(1);
    assert!(e.kv_reserve(0, P).unwrap());
    e.set_lane_pinned(0, !victim);
    let neighbour = pool(&e).ownership().1[0].clone();
    if draft {
        let z = DeviceBuf {
            id: 0,
            size_bytes: 0,
            offset_bytes: 0,
        };
        e.drafter = Some(crate::drafter::Drafter::DFlash2(
            crate::dflash2::DFlash2Drafter::snapshot_fixture(e.backend.clone(), z),
        ));
    }
    e.kv_ensure(1, 2 * P).unwrap();
    e.kv_ensure_local(1, Some(0), 0, 2 * P).unwrap();
    e.kv_ensure_drafter(1, 0, 2 * P).unwrap();
    let bufs = e.kv_pool.as_ref().unwrap().1;
    for buf in [bufs.k, bufs.ks, bufs.v, bufs.vs] {
        let h = e.backend.alloc_pinned(buf.size_bytes).unwrap();
        unsafe {
            for (i, v) in e
                .backend
                .pinned_as_mut_slice(h)
                .unwrap()
                .iter_mut()
                .enumerate()
            {
                *v = (i % 239 + 1) as u8;
            }
        }
        e.backend
            .memcpy_h2d_async(buf, 0, h, 0, buf.size_bytes, e.tide.compute_stream)
            .unwrap();
        e.backend.free_pinned(h).unwrap();
    }
    unique(&e);
    let before = snapshot_bytes(&mut e, 2 * P);
    let prev = snapshot_bytes(&mut e, P);
    let sconv = e
        .sconv_regions()
        .iter()
        .map(|b| b.size_bytes)
        .sum::<usize>();
    let pb = e.pool_page_bytes();
    let len = sconv + requested * pb;
    let host = e.backend.alloc_pinned(len).unwrap();
    let mut expected = (0..len).map(|i| (i % 251) as u8).collect::<Vec<_>>();
    unsafe {
        e.backend
            .pinned_as_mut_slice(host)
            .unwrap()
            .copy_from_slice(&expected);
    }
    let snap = SeqSnapshot {
        pos: P,
        drafter_valid: draft,
        host,
    };
    if short {
        unchanged(&mut e, |e| e.restore_state(&snap, global).is_err());
        assert_eq!(before, snapshot_bytes(&mut e, 2 * P));
    } else {
        if !global {
            let start = sconv + 40 * pb;
            let old = sconv
                + pool(&e)
                    .snapshot_pages(1, P, draft)
                    .local
                    .iter()
                    .map(Vec::len)
                    .sum::<usize>()
                    * pb;
            expected[start..start + 8 * pb].copy_from_slice(&prev[old..old + 8 * pb]);
        }
        e.restore_state(&snap, global).unwrap();
        assert_eq!(pool(&e).pages_free(), 0);
        assert_eq!(
            pool(&e).snapshot_pages(1, P, draft).total_pages(),
            requested
        );
        assert_eq!(expected, snapshot_bytes(&mut e, P));
        assert_eq!(pool(&e).ownership().1[0], neighbour);
    }
    unique(&e);
}
#[test]
fn restore_retain_target_exact() {
    populated_restore(false, false, false, false);
}
#[test]
fn restore_retain_target_short() {
    populated_restore(false, false, true, false);
}
#[test]
fn restore_retain_draft_exact() {
    populated_restore(false, true, false, false);
}
#[test]
fn restore_retain_draft_short() {
    populated_restore(false, true, true, false);
}
#[test]
fn restore_replace_target_exact() {
    populated_restore(true, false, false, false);
}
#[test]
fn restore_replace_target_short() {
    populated_restore(true, false, true, false);
}
#[test]
fn restore_replace_draft_exact() {
    populated_restore(true, true, false, false);
}
#[test]
fn restore_replace_draft_short() {
    populated_restore(true, true, true, false);
}
#[test]
fn restore_short_preserves_reclaimable_neighbour() {
    populated_restore(true, true, true, true);
}
#[test]
fn global_table_and_lane_range_limits() {
    let mut e = fixture_with_limit(32, 1024, 4 * P);
    // Isolate the physical table limit from the independent per-lane logical limit.
    e.lane_max_seq[0] = 8 * P;
    e.configure_elastic_kv(32, 96);
    unchanged(&mut e, |e| !e.kv_reserve(0, 4 * P + 1).unwrap());
    assert!(e.kv_reserve(0, 4 * P).unwrap());
    unchanged(&mut e, |e| !e.kv_reserve(0, 4 * P + 1).unwrap());
    e.lane_max_seq[0] = P;
    unchanged(&mut e, |e| !e.kv_reserve(0, P + 1).unwrap());
    unchanged(&mut e, |e| e.kv_ensure_local(0, None, 0, P + 1).is_err());
    unchanged(&mut e, |e| e.kv_ensure_drafter(0, 0, P + 1).is_err());
}
#[test]
fn reclaim_and_growth_together_cover_shortfall() {
    let mut e = fixture(16, 1024);
    e.add_lanes(2, 256 * P).unwrap();
    e.kv_ensure(1, P).unwrap();
    e.kv_ensure(2, P).unwrap();
    e.set_lane_pinned(2, true);
    let pinned = pool(&e).ownership().1[2].clone();
    e.configure_elastic_kv(16, 24);
    e.kv_ensure(0, 2 * P).unwrap();
    assert_eq!(pool(&e).pages_free(), 0);
    assert_eq!(pool(&e).pages_total(), 24);
    let (_, lanes, _, lost) = pool(&e).ownership();
    assert_eq!(lanes[2], pinned);
    assert_eq!(lost, [false, true, false]);
    unique(&e);
}
#[test]
fn capped_growth_is_not_partial() {
    let mut e = fixture(8, 1024);
    e.configure_elastic_kv(8, 15);
    unchanged(&mut e, |e| !e.kv_reserve(0, 2 * P).unwrap());
}
#[test]
fn rounded_growth_must_fit_expert_floor() {
    let mut e = fixture(7, 257);
    e.configure_elastic_kv(7, 1024);
    assert!(e.pool_page_bytes() <= e.tide.nvfp4_layout.aligned_slab_bytes);
    assert!((768 - 7) * e.pool_page_bytes() > e.tide.nvfp4_layout.aligned_slab_bytes);
    unchanged(&mut e, |e| !e.kv_reserve(0, P).unwrap());
}
#[test]
fn out_of_range_restore_keeps_populated_lane() {
    let mut e = fixture_with_limit(64, 1024, 4 * P);
    e.lane_max_seq[0] = 8 * P;
    e.kv_ensure(0, P).unwrap();
    let snap = SeqSnapshot {
        pos: 4 * P + 1,
        drafter_valid: false,
        host: e.backend.alloc_pinned(0).unwrap(),
    };
    unchanged(&mut e, |e| e.restore_state(&snap, true).is_err());
}
#[test]
fn standalone_local_shortfall() {
    let mut e = fixture(4, 256);
    unchanged(&mut e, |e| e.kv_ensure_local(0, None, 0, P).is_err());
}
#[test]
fn standalone_drafter_shortfall() {
    let mut e = fixture(4, 256);
    unchanged(&mut e, |e| e.kv_ensure_drafter(0, 0, P).is_err());
}
#[test]
fn reclaim_only_idle_neighbour() {
    let mut e = fixture(16, 256);
    e.add_lanes(2, 256 * P).unwrap();
    e.kv_ensure(1, P).unwrap();
    e.kv_ensure(2, P).unwrap();
    e.set_lane_pinned(2, true);
    let pinned = pool(&e).ownership().1[2].clone();
    e.kv_ensure(0, P).unwrap();
    let (_, lanes, _, lost) = pool(&e).ownership();
    assert_eq!(lost, [false, true, false]);
    assert_eq!(lanes[2], pinned);
    unique(&e);
}
#[test]
fn feasible_growth_preserves_pinned_pages() {
    let mut e = fixture(8, 1024);
    e.add_lanes(1, 256 * P).unwrap();
    e.kv_ensure(1, P).unwrap();
    e.set_lane_pinned(1, true);
    let pinned = pool(&e).ownership().1[1].clone();
    e.configure_elastic_kv(8, 24);
    e.kv_ensure(0, 2 * P).unwrap();
    assert_eq!(pool(&e).pages_total(), 24);
    assert_eq!(pool(&e).pages_free(), 0);
    assert_eq!(pool(&e).ownership().1[1], pinned);
    assert!(e.tide.pool_slots().0 < 1024);
    assert_eq!(e.tide.pool_slots().1, 17);
    unique(&e);
}
