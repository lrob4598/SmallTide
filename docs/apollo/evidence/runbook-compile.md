# Issue #4 — reject this two-fragment direct reader

The candidate spilled **133 VGPRs**, versus **1** in the baseline. Its private segment rose from **8 to 448 bytes per lane**. This fails the spill gate even though the compiler reported the same occupancy for both. Stop here: no numerical or GPU timing trial for this candidate. This result is independent of issue #1 and does not rule out a different reader design.

| Run ID | Query vectors per workgroup | VGPRs | SGPRs | VGPR spills | SGPR spills | Private bytes/lane | LDS bytes/workgroup | Compiler estimate, waves/SIMD |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `qf4-20261129-a` · baseline | 16 | 192 | 55 | 1 | 0 | 8 | 52,864 | 8 |
| `qf4-20261129-b` · candidate | 32 | 192 | 62 | 133 | 0 | 448 | 55,040 | 8 |

Both rows describe `smalltide_attn_prefill_wmma`, wave32, 128 threads per launch workgroup. Counts and fixed segment sizes are from the matching ELF kernel descriptor metadata and compiler resource remarks. Occupancy is the compiler estimate, not measured residency at that launch size. Spills are compiler counts, not measured scratch transactions.

**What changed.** Each of the four waves still owns its absolute key tiles modulo four. Within that wave the candidate decodes a packed V tile once and feeds each `vf` into two WMMA operations, one for each adjacent 16-query fragment. Each has its own Q, masked softmax and output accumulation. The two reductions reuse merge LDS sequentially. Only the target direct reader and its dispatch grid change; predecoded tiles, split verifier, drafter and pager do not. This is not the retired same-tile-across-waves proposal.

**Provenance.** Public base `955fd49be243e82837d0b9c1179fa3df795cf81b` and deployed source `0474f40` have identical tracked tree `03c7e1cb022c2b53c0c56448b9582e46ca87a39b`. No earlier qualifying A/B was found in the reviewed issue, fork heads, worktrees or retained SmallTide evidence. The research proposal specified a screen, not an implementation. This baseline is a fresh compile, not a hash claim about the deployed executable.

**Reproduce.** the privately retained `candidate.patch` is the complete change against that public base. On Apollo, `bash replay.sh <repository-with-base> <new-scratch-directory>` exports the pinned source twice, applies only the candidate patch to B, runs identical builds in device-isolated sandboxes, extracts the gfx1201 ELF from each HIP bundle and compares both ELF and bundle against the archived bytes. A clean replay matched all four files. Compiler: AMD clang `24.0.0git`, LLVM commit `d6f6cb691863e9258034ab48c1dfce21689d5606`; both runs used `hipcc --genco --offload-arch=gfx1201 -O3 -ffast-math -Rpass-analysis=kernel-resource-usage kernels/core_ops.hip -o screen.hsaco`.

| Run | gfx1201 ELF SHA-256 |
|---|---|
| A | `c2f58f69d37fa3ef6c727bded13ab6aed21e5d40b88a18018851434d2078fc64` |
| B | `c3c4f9558f7701f7b10e31a95174a3038e30a5dd9fe6db3df5eb854f091580bb` |


No GPU execution or numerical equivalence claim. Raw build artifacts retained privately.
