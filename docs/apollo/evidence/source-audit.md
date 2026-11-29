# C/D: what the CPU audit rules out

**C — planner test.** Run `audit_repeated`, deployed baseline. With 1, 2, 4 and 8 rows requesting the same initially missing expert the [scheduler](../../../crates/smalltide-tide/src/scheduler.rs) planned 1, 1, 1 and 1 transfers. With distinct experts it planned 1, 2, 4 and 8. These counts are not DMA measurements.

**D — target reader inspection.** In the [direct prefill reader](../../../crates/smalltide-backend-hip/kernels/prefill_ops.hip), inspect the key-tile loop around lines 1167–1180 and the load/use sites around 1215–1253 and 1305–1334 at the public base. Four waves partition key tiles by tile number modulo four. Adding a workgroup barrier does not remove a second same-tile wave visit. Reuse across query workgroups and the separate draft reader remain different questions. No performance saving was measured by this source audit.
