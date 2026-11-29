//! Synchronous byte-copy HAL; this fixture never dispatches a compute kernel.
#![allow(unused_variables)]
use smalltide_core::{backend::*, DType, Result};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
};
#[derive(Default)]
pub(super) struct Host {
    mem: Mutex<HashMap<u64, Box<[u8]>>>,
    pub(super) ids: AtomicUsize,
    pub writes: AtomicUsize,
}
impl Host {
    fn alloc(&self, n: usize) -> u64 {
        let id = self.ids.fetch_add(1, Ordering::Relaxed) as u64 + 1;
        self.mem
            .lock()
            .unwrap()
            .insert(id, vec![0; n].into_boxed_slice());
        id
    }
    fn copy(&self, to: u64, i: usize, from: u64, j: usize, n: usize) {
        let mut m = self.mem.lock().unwrap();
        let bytes = m[&from][j..j + n].to_vec();
        m.get_mut(&to).unwrap()[i..i + n].copy_from_slice(&bytes);
    }
}
macro_rules! kernels { ($(fn $name:ident($($args:tt)*) -> $ret:ty;)*) => {$(fn $name($($args)*) -> $ret { panic!("unexpected CPU fixture call: {}", stringify!($name)) })*}; }
impl ComputeBackend for Host {
    fn alloc_device(&self, size_bytes: usize) -> Result<DeviceBuf> {
        Ok(DeviceBuf {
            id: self.alloc(size_bytes),
            size_bytes,
            offset_bytes: 0,
        })
    }
    fn free_device(&self, buf: DeviceBuf) -> Result<()> {
        self.mem.lock().unwrap().remove(&buf.id);
        Ok(())
    }
    fn alloc_pinned(&self, size_bytes: usize) -> Result<PinnedBuf> {
        Ok(PinnedBuf {
            id: self.alloc(size_bytes),
            size_bytes,
        })
    }
    fn free_pinned(&self, buf: PinnedBuf) -> Result<()> {
        self.mem.lock().unwrap().remove(&buf.id);
        Ok(())
    }
    unsafe fn pinned_as_mut_slice(&self, buf: PinnedBuf) -> Result<&mut [u8]> {
        // SAFETY: allocations are boxed (stable address); fixture accesses are synchronous
        // and the caller must keep the buffer live and exclusively borrowed.
        let mut m = self.mem.lock().unwrap();
        let b = m.get_mut(&buf.id).unwrap();
        Ok(unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr(), buf.size_bytes) })
    }
    fn create_stream(&self, kind: QueueKind) -> Result<Stream> {
        Ok(Stream(1))
    }
    fn destroy_stream(&self, stream: Stream) -> Result<()> {
        Ok(())
    }
    fn create_event(&self) -> Result<Event> {
        Ok(Event(1))
    }
    fn destroy_event(&self, event: Event) -> Result<()> {
        Ok(())
    }
    fn record_event(&self, event: Event, stream: Stream) -> Result<()> {
        Ok(())
    }
    fn stream_wait_event(&self, stream: Stream, event: Event) -> Result<()> {
        Ok(())
    }
    fn sync_event(&self, event: Event) -> Result<()> {
        Ok(())
    }
    fn query_event(&self, event: Event) -> Result<bool> {
        Ok(true)
    }
    fn sync_stream(&self, stream: Stream) -> Result<()> {
        Ok(())
    }
    fn memcpy_d2h_async(
        &self,
        dst: PinnedBuf,
        dst_offset: usize,
        src: DeviceBuf,
        src_offset: usize,
        len: usize,
        stream: Stream,
    ) -> Result<()> {
        self.copy(
            dst.id,
            dst_offset,
            src.id,
            src.offset_bytes + src_offset,
            len,
        );
        Ok(())
    }
    fn memcpy_h2d_async(
        &self,
        dst: DeviceBuf,
        dst_offset: usize,
        src: PinnedBuf,
        src_offset: usize,
        len: usize,
        stream: Stream,
    ) -> Result<()> {
        self.writes.fetch_add(1, Ordering::Relaxed);
        self.copy(
            dst.id,
            dst.offset_bytes + dst_offset,
            src.id,
            src_offset,
            len,
        );
        Ok(())
    }
    fn memcpy_d2h_sync(
        &self,
        dst: &mut [u8],
        src: DeviceBuf,
        src_offset: usize,
        stream: Stream,
    ) -> Result<()> {
        let j = src.offset_bytes + src_offset;
        dst.copy_from_slice(&self.mem.lock().unwrap()[&src.id][j..j + dst.len()]);
        Ok(())
    }
    fn zero_f32(&self, dst: DeviceBuf, n: usize, stream: Stream) -> Result<()> {
        self.mem.lock().unwrap().get_mut(&dst.id).unwrap()
            [dst.offset_bytes..dst.offset_bytes + n * 4]
            .fill(0);
        Ok(())
    }
    fn device_address(&self, buf: DeviceBuf) -> Result<u64> {
        Ok(buf.id)
    }
    kernels! {
    fn device_info(&self) -> Result<DeviceInfo>;
    fn memcpy_d2d_async( &self, dst: DeviceBuf, dst_offset: usize, src: DeviceBuf, src_offset: usize, len: usize, stream: Stream, ) -> Result<()>;
    fn rms_norm( &self, out: DeviceBuf, x: DeviceBuf, weight: DeviceBuf, rows: usize, hidden: usize, eps: f32, stream: Stream, ) -> Result<()>;
    fn matmul( &self, out: DeviceBuf, x: DeviceBuf, weight: DeviceBuf, weight_dtype: DType, m: usize, n: usize, k: usize, stream: Stream, ) -> Result<()>;
    fn gemv_fp8( &self, out: DeviceBuf, x: DeviceBuf, w_fp8: DeviceBuf, row_scales: DeviceBuf, n_rows: usize, k_cols: usize, stream: Stream, ) -> Result<()>;
    fn gemv_f32( &self, out: DeviceBuf, x: DeviceBuf, w_f32: DeviceBuf, n_rows: usize, k_cols: usize, stream: Stream, ) -> Result<()>;
    fn moe_swiglu_indirect( &self, out: DeviceBuf, x: DeviceBuf, expert_pool: DeviceBuf, slot_table: DeviceBuf, topk_ids: DeviceBuf, topk_weights: DeviceBuf, params: MoeDispatchParams, stream: Stream, ) -> Result<()>;
    fn moe_swiglu_indirect_with_scratch( &self, out: DeviceBuf, mid_scratch: DeviceBuf, x: DeviceBuf, expert_pool: DeviceBuf, slot_table: DeviceBuf, topk_ids: DeviceBuf, topk_weights: DeviceBuf, params: MoeDispatchParams, stream: Stream, ) -> Result<()>;
    fn router_topk8( &self, topk_ids: DeviceBuf, topk_weights: DeviceBuf, x: DeviceBuf, gate_w: DeviceBuf, gate_b: Option<DeviceBuf>, hidden_size: usize, route_scale: f32, stream: Stream, ) -> Result<()>;
    fn sconv_k4_decode( &self, out: DeviceBuf, state: DeviceBuf, x: DeviceBuf, weight: DeviceBuf, dyn_taps: Option<DeviceBuf>, dim: usize, head_dim: usize, stream: Stream, ) -> Result<()>;
    fn head_l2_clip( &self, x: DeviceBuf, scale: Option<DeviceBuf>, n_heads: usize, head_dim: usize, threshold: f32, stream: Stream, ) -> Result<()>;
    fn value_norm_no_gamma( &self, v: DeviceBuf, n_kv_heads: usize, head_dim: usize, eps: f32, stream: Stream, ) -> Result<()>;
    fn rel_table( &self, table: DeviceBuf, r: DeviceBuf, rel_proj: DeviceBuf, n_heads: usize, rel_extent: usize, stream: Stream, ) -> Result<()>;
    fn kv_store_fp8_decode( &self, k_cache: DeviceBuf, k_scales: DeviceBuf, v_cache: DeviceBuf, v_scales: DeviceBuf, k_in: DeviceBuf, v_in: DeviceBuf, n_kv_heads: usize, max_seq: usize, head_dim: usize, slot_pos: usize, stream: Stream, ) -> Result<()>;
    fn flash_decode_fp8( &self, out: DeviceBuf, partial_out: DeviceBuf, partial_m: DeviceBuf, partial_l: DeviceBuf, q: DeviceBuf, k_cache: DeviceBuf, k_scales: DeviceBuf, v_cache: DeviceBuf, v_scales: DeviceBuf, rel_table: Option<DeviceBuf>, sink_logit: Option<DeviceBuf>, params: FlashDecodeParams, stream: Stream, ) -> Result<()>;
    fn gate_attn_sigmoid_mul( &self, out: DeviceBuf, attn: DeviceBuf, gate: DeviceBuf, n: usize, stream: Stream, ) -> Result<()>;
    fn attn_res_mix( &self, out: DeviceBuf, blocks: Option<DeviceBuf>, cur: DeviceBuf, queries: DeviceBuf, num_blocks: usize, num_queries: usize, hidden: usize, eps: f32, normalize_values: bool, stream: Stream, ) -> Result<()>;
    fn loop_control_prep( &self, out: DeviceBuf, cur: DeviceBuf, msg: DeviceBuf, hidden: usize, eps: f32, stream: Stream, ) -> Result<()>;
    fn loop_control_apply( &self, out: DeviceBuf, cur: DeviceBuf, msg: DeviceBuf, gain_raw: DeviceBuf, forget_raw: DeviceBuf, n: usize, stream: Stream, ) -> Result<()>;
    fn vec_add( &self, out: DeviceBuf, a: DeviceBuf, b: DeviceBuf, n: usize, stream: Stream, ) -> Result<()>;
    fn vec_scale(&self, x: DeviceBuf, alpha: f32, n: usize, stream: Stream) -> Result<()>;
    fn vec_copy(&self, dst: DeviceBuf, src: DeviceBuf, n: usize, stream: Stream) -> Result<()>;
    fn final_logit_softcap( &self, logits: DeviceBuf, vocab_size: usize, cap: f32, stream: Stream, ) -> Result<()>;
    fn argmax_partial_f32( &self, out_vals: DeviceBuf, out_idx: DeviceBuf, x: DeviceBuf, n: usize, stream: Stream, ) -> Result<()>;
    fn gemm_fp8_rows_decode(&self, y: DeviceBuf, x: DeviceBuf, w_fp8: DeviceBuf, row_scales: DeviceBuf, rows: usize, n_rows: usize, k_cols: usize, stream: Stream) -> Result<()>;
    fn gemm_fp8_rows(&self, y: DeviceBuf, x: DeviceBuf, w_fp8: DeviceBuf, row_scales: DeviceBuf, rows: usize, n_rows: usize, k_cols: usize, stream: Stream) -> Result<()>;
    fn gemm_f32_rows(&self, y: DeviceBuf, x: DeviceBuf, w: DeviceBuf, rows: usize, n_rows: usize, k_cols: usize, stream: Stream) -> Result<()>;
    fn attn_res_mix_rows(&self, out: DeviceBuf, blocks: Option<DeviceBuf>, cur: DeviceBuf, queries: DeviceBuf, num_blocks: usize, num_queries: usize, hidden: usize, eps: f32, rows: usize, stream: Stream) -> Result<()>;
    fn head_l2_clip_rows(&self, x: DeviceBuf, scale: Option<DeviceBuf>, total_heads: usize, head_dim: usize, heads_per_row: usize, threshold: f32, tau: Option<(usize, f32, f32)>, stream: Stream) -> Result<()>;
    fn sconv_k4_rows_hist(&self, out: DeviceBuf, state: DeviceBuf, x: DeviceBuf, weight: DeviceBuf, dyn_taps: Option<DeviceBuf>, dim: usize, head_dim: usize, rows: usize, dyn_stride: usize, hist: Option<DeviceBuf>, stream: Stream) -> Result<()>;
    fn sconv_rewind(&self, entries: DeviceBuf, n: usize, max_dim: usize, keep: usize, stream: Stream) -> Result<()>;
    fn moe_rows_grouped(&self, mid: DeviceBuf, tmp: DeviceBuf, x: DeviceBuf, xscratch: DeviceBuf, route: DeviceBuf, slot_table: DeviceBuf, pool: DeviceBuf, desc: DeviceBuf, rows: usize, params: MoeDispatchParams, stream: Stream) -> Result<()>;
    fn moe_post_rows(&self, out: DeviceBuf, tmp: DeviceBuf, slot_table: DeviceBuf, route: DeviceBuf, rows: usize, hidden: usize, stream: Stream) -> Result<()>;
    fn moe_post_sconv_rows(&self, cur: DeviceBuf, ffn_inp: DeviceBuf, tmp: DeviceBuf, slot_table: DeviceBuf, route: DeviceBuf, state: DeviceBuf, weight: DeviceBuf, hist: Option<DeviceBuf>, hidden: usize, rows: usize, stream: Stream) -> Result<()>;
    fn mix_rows(&self, p: MixRowsParams, stream: Stream) -> Result<()>;
    fn ctrl_prep_multi(&self, items: &[(DeviceBuf, DeviceBuf, DeviceBuf)], hidden: usize, eps: f32, rows: usize, stream: Stream) -> Result<()>;
    fn ctrl_apply_norm_multi(&self, items: &[(DeviceBuf, DeviceBuf, DeviceBuf, DeviceBuf, DeviceBuf, Option<(DeviceBuf, DeviceBuf)>)], hidden: usize, eps: f32, rows: usize, stream: Stream) -> Result<()>;
    fn f32_to_f16(&self, out: DeviceBuf, x: DeviceBuf, n: usize, stream: Stream) -> Result<()>;
    fn dspark_mix_rms(&self, out: DeviceBuf, taps: DeviceBuf, tap_stride: usize, alpha: [f32; 4], w: DeviceBuf, rows: usize, d: usize, eps: f32, stream: Stream) -> Result<()>;
    fn dspark_head_norm_rope(&self, x: DeviceBuf, w: DeviceBuf, nh: usize, rows: usize, pos0: usize, theta: f32, eps: f32, stream: Stream) -> Result<()>;
    fn dspark_ctx_store(&self, kc: DeviceBuf, vc: DeviceBuf, k: DeviceBuf, v: DeviceBuf, pos0: usize, rows: usize, ring: usize, dim: usize, stream: Stream) -> Result<()>;
    fn dspark_attn(&self, out: DeviceBuf, q: DeviceBuf, kb: DeviceBuf, vb: DeviceBuf, kc: DeviceBuf, vc: DeviceBuf, rows: usize, p: usize, lo: usize, ring: usize, nh: usize, nkv: usize, nblk: usize, scale: f32, stream: Stream) -> Result<()>;
    fn silu_mul(&self, out: DeviceBuf, g: DeviceBuf, u: DeviceBuf, n: usize, stream: Stream) -> Result<()>;
    fn dspark_markov_step(&self, z: DeviceBuf, raw: DeviceBuf, state: DeviceBuf, latent: DeviceBuf, w1: DeviceBuf, drafts: DeviceBuf, step: usize, anchor: u32, h: DeviceBuf, frnn: DeviceBuf, rnn_w: DeviceBuf, rnn_b: DeviceBuf, base: DeviceBuf, fold_b: DeviceBuf, fold16: DeviceBuf, pmax: DeviceBuf, pidx: DeviceBuf, r: usize, d: usize, v: usize, cap: f32, stream: Stream) -> Result<()>;
    fn argmax_rows(&self, out: DeviceBuf, x: DeviceBuf, rows: usize, n: usize, stream: Stream) -> Result<()>;
    fn sconv_k4_rows(&self, out: DeviceBuf, state: DeviceBuf, x: DeviceBuf, weight: DeviceBuf, dyn_taps: Option<DeviceBuf>, dim: usize, head_dim: usize, rows: usize, dyn_stride: usize, stream: Stream) -> Result<()>;
    fn kv_store_fp8_rows(&self, k_cache: DeviceBuf, k_scales: DeviceBuf, v_cache: DeviceBuf, v_scales: DeviceBuf, k_in: DeviceBuf, v_in: DeviceBuf, n_kv_heads: usize, max_seq: usize, head_dim: usize, pos0: usize, rows: usize, is_local: bool, page_table: Option<DeviceBuf>, v_q4: bool, stream: Stream) -> Result<()>;
    fn attn_prefill_fp8(&self, out: DeviceBuf, q: DeviceBuf, k_cache: DeviceBuf, k_scales: DeviceBuf, v_cache: DeviceBuf, v_scales: DeviceBuf, rel_table: Option<DeviceBuf>, sinks: Option<DeviceBuf>, params: PrefillAttnParams, stream: Stream) -> Result<()>;
    fn router_topk8_rows(&self, route: DeviceBuf, logits: DeviceBuf, bias: Option<DeviceBuf>, route_scale: f32, rows: usize, row_stride_words: usize, stream: Stream) -> Result<()>;
    fn loop_control_prep_rows(&self, out: DeviceBuf, cur: DeviceBuf, msg: DeviceBuf, hidden: usize, eps: f32, rows: usize, stream: Stream) -> Result<()>;
    fn moe_grouped(&self, out: DeviceBuf, mid: DeviceBuf, tmp: DeviceBuf, x: DeviceBuf, route: DeviceBuf, pool: DeviceBuf, desc: DeviceBuf, params: GroupedMoeParams, reduce: bool, stream: Stream) -> Result<()>;
    fn moe_decode_experts(&self, mid: DeviceBuf, tmp: DeviceBuf, x: DeviceBuf, pool: DeviceBuf, slot_table: DeviceBuf, topk_ids: DeviceBuf, params: MoeDispatchParams, stream: Stream) -> Result<()>;
    fn moe_decode_rows(&self, mid: DeviceBuf, tmp: DeviceBuf, x: DeviceBuf, pool: DeviceBuf, slot_table: DeviceBuf, route: DeviceBuf, rows: usize, params: MoeDispatchParams, stream: Stream) -> Result<()>;
    fn moe_decode_post(&self, out: DeviceBuf, tmp: DeviceBuf, slot_table: DeviceBuf, topk_ids: DeviceBuf, topk_weights: DeviceBuf, top_k: usize, sconv: Option<(DeviceBuf, DeviceBuf, DeviceBuf)>, hidden: usize, stream: Stream) -> Result<()>;
    fn attn_prep_decode(&self, p: AttnPrepParams, stream: Stream) -> Result<()>;
    fn attn_prep_rows(&self, p: AttnPrepParams, hist: Option<(DeviceBuf, DeviceBuf)>, pos0: usize, is_local: bool, rows: usize, tau: Option<(f32, f32)>, stream: Stream) -> Result<()>;
    fn fused_mix_decode(&self, p: FusedMixParams, stream: Stream) -> Result<()>;
    fn gemv_multi_rows(&self, segs: &[GemvSegment], rows: usize, stream: Stream) -> Result<()>;
    fn gemv_multi(&self, segs: &[GemvSegment], stream: Stream) -> Result<()>;
    fn moe_reduce_rows(&self, out: DeviceBuf, tmp: DeviceBuf, hidden: usize, rows: usize, stream: Stream) -> Result<()>;
    fn logits_filter_rows( &self, out_idx: DeviceBuf, out_val: DeviceBuf, counts: DeviceBuf, row_max: DeviceBuf, scratch: DeviceBuf, x: DeviceBuf, rows: usize, n: usize, margin: f32, cap: usize, stream: Stream, ) -> Result<()>;
    }
}
