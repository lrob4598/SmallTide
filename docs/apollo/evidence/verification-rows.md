# Card E — which rows actually run?

Source inspection of Apollo baseline `0474f40`, not a hardware measurement of wasted time. Links below use its [tree-identical public revision](https://github.com/lrob4598/SmallTide/commit/955fd49be243e82837d0b9c1179fa3df795cf81b).

1. **Propose:** the [single-lane scheduler](https://github.com/lrob4598/SmallTide/blob/955fd49be243e82837d0b9c1179fa3df795cf81b/crates/smalltide-cli/src/server.rs#L1703-L1796) selects width 2–8 including the anchor. Adaptive may submit fewer positions than proposed. Context, drafter coherence and reservation failures can bypass speculation.
2. **Draft:** [DFlash2](../../../crates/smalltide-model-inkling2/src/dflash2.rs) computes an eight-row inner block. It selects outputs for the requested positions; deleting rows is not known to preserve valid outputs.
3. **Verify:** the target [engine](../../../crates/smalltide-model-inkling2/src/engine.rs) receives the actual slice, 1–8 tokens. It does not route eight expert rows for every verification. For the tested 24 query heads / 8 KV heads, the [split-attention dispatch](../../../crates/smalltide-backend-hip/src/backend.rs) needs `ceil(3 × width / 16)` query tiles per KV head when that path is selected.

| Selected width | Useful query vectors | Physical tile positions |
|---:|---:|---:|
| 5 | 15 | 16 |
| 6 | 18 | 32 |
| 7 | 21 | 32 |

The 5→6 boundary is not proof of 14 unnecessary tokens, removable math or a latency saving. Some grouped dense projections separately switch dispatch at four rows. The [cold width-four screen](coding.json) measured time to passing edits; it did not isolate padding, inject identical draft proposals, establish per-row logit parity, or qualify warm width four.
