# Apollo: what ran and what to review

[Q3 delivery and qualification](Q3.md) tracks the pinned GGUF port and the RX 9070 XT control; it is not a release announcement.

Start here, Neon and Codex. This index reconciles the November 28, 2026 Apollo qualification packet with the [November 29 public build and smoke record](https://github.com/lrob4598/SmallTide/blob/c28134f8973bde7a4a0384cc59eac72931301ce7/docs/apollo/BUILD.md). PR #6 records engineering evidence; PR #7 publishes the build source. Neither PR is a release. For cold near-limit retrieval with short answers, review the all-tiles pilot. For coding, retain local tiles and adaptive drafting. For the resize release, review refusal semantics before another speed benchmark.

## Which build?

**Integration update, 2026-11-29.** The [#6 evidence merge](https://github.com/lrob4598/SmallTide/commit/60b97cbeba2237e6afdaa95f8337cb859fa6f5e0) preceded the [#7 build merge](https://github.com/lrob4598/SmallTide/commit/bea6c30febf05dc0bcd5054a5ccbd54ad0caac65). The public `main` checked for this update is `bea6c30febf05dc0bcd5054a5ccbd54ad0caac65`; its README links both this index and the Apollo build record. Neither merge authorizes a release, deployment, default change or GPU trial. The experimental resize branch remains separate.

| State | Source and scope |
|---|---|
| Public base | Fork `main` and upstream `raspy135/SmallTide` at `9be9d27bee08a1372c1d5e53592e9914efb6c6bb` at review. This is the merge base for both private revisions. |
| Last verified deployment | `0474f40f252800ea9dbe7df6ed178ee6d5de2558`: upstream base plus [tool-call loop-detector change and regression test](diffs/01-tool-json.patch). Long repetitions inside tool arguments are not evidence of a generation loop. |
| Tested privately, not deployed | `437c6e0ac24a6da385f01378d66e9a8185511c21`: direct child of the deployed revision, adding only the [elastic capacity calculation and tests](diffs/02-elastic-resize.patch). No other intervening Apollo commits. |
| After closeout | No newer deployment or active-profile title wire check verified for this handoff. A saved profile, tested patch, or public diff is not a deployment record. |
| Fresh public build | Public `955fd49be243e82837d0b9c1179fa3df795cf81b` has the deployed tracked tree and matching resolved dependency lock. The executables have different hashes. Release build and four loop-detector tests passed. See the [request-by-request smoke record and qualification limits](https://github.com/lrob4598/SmallTide/blob/c28134f8973bde7a4a0384cc59eac72931301ce7/docs/apollo/BUILD.md#which-result-belongs-to-which-revision). The separate experimental `57219ff` matches the private resize tree. |

Reference: RX 9070 XT (16 GB), Inkling-2-Mini, monitor profile, local V tiles, chunk 512, native NVFP4/MXFP8 experts, k8v4, adaptive DFlash. Qualification target: 131,072 tokens, not 262K. The source IDs above identify the private trees; the patches expose their exact parent-to-child source changes without importing either commit or its ancestry. Inspect in order from the public base. No model weights or executable helper are included.

## Decisions and evidence

| Decision | What the test actually established |
|---|---|
| Prepare title-only bypass for the local route | [B3, two trials per arm](evidence/title-B3.json): normal title caching left 22,893 reusable tokens and the next 64-token response took 80.23–80.24 s. Title-only `cache_prompt: false` retained 78,516 and took 4.74–5.12 s; no title took 0.54 s. These are **whole follow-up responses**, not TTFT; title-test TTFT is unknown. Research reports the profile patch generator passed fixture scope and reapplication checks; it is not included or independently re-tested here. Approval bypass was separately approved. |
| Accept slot arithmetic; hold release | [A-card and A-floor](evidence/resize-sql.json): both grow/shrink cycles restored all 2,331 NVFP4 slots. On refusal at the 256-slot floor, configured capacity stayed fixed but free pages fell from 1,280 to zero. Historical neighbour eviction is unknown. The upstream [pager](../../crates/smalltide-model-inkling2/src/kv_pager.rs) and both private commits have identical pager blob `b29fa8f54dd9e067e6d8d9c07fe7b24dc35809c9`. |
| Retire the 4,608-page SQL replay | [Cold and BIRCH-conditioned A2 matrices](evidence/resize-sql.json): 32 build-only comparisons, zero emitted-channel differences. Each build failed cold structured SQL 4/4 and passed conditioned SQL 4/4. That does not reconstruct the old run or establish identical internal logits. The remaining release decision is page ownership on predictable refusal. |
| Keep local/adaptive for coding | [Cold 58K screen and calibration](evidence/coding.json): all 12 cold edits passed; all tiles, draft-off and width four missed the 5% full-workflow gain. Width-four runs decoded at about 67 vs 63 tok/s. At fixed output and 15% decode share, `0.15 × (1 − 63/67) ≈ 0.9%` less wall time is an **estimate**, not a warm measurement. Eight warm code edits passed; none of their approvals qualified. |
| Keep all tiles as an opt-in cold pilot | [BIRCH L1/L2/V1/V2; held-out CEDAR HL/HV](evidence/prefill.json): near 128K, BIRCH cold prefill fell from about 223 to 113 s, at ~256 MiB of workspace and 26 fewer NVFP4 plus 19 fewer MXFP8 slots in the matched configuration. Not a universal decode win. V1 shrink/regrowth totalled 5.982 s; that is opportunity size, not savings. |
| Close two unproductive paths | [CPU audit C/D](evidence/source-audit.md): shared expert demand already coalesces at the scheduler. The target direct reader does not assign the same packed tile to multiple waves within its workgroup. Neither result proves zero physical transfer cost or zero reuse across workgroups. The two-fragment idea is a separate compile experiment. |
| E — Verification rows | [Source paths and width 5/6/7 table](evidence/verification-rows.md), `0474f40`: eight inner drafter rows are not eight target rows. The target verifies the selected slice. Width 5→6 crosses a query-tile boundary, not a measured speedup. [Width-four hardware rows](evidence/coding.json) did not establish a 5% cold workflow gain. |

## Return-packet crosswalk

| Family and revision | Evidence, including failures | What it does not establish |
|---|---|---|
| A1 historical, `0474f40`; A-card/A-floor, `437c6e0` | [Card and refusal snapshots](evidence/resize-sql.json). Deployed CPU round trips failed on both archived page sequences; candidate arithmetic passed. Six recorded returns lost 12 slots on deployed. On candidate, post-refusal SQL returned 33 placeholders; a later request completed. | Capacity recovery is not a throughput result. Later service does not prove refusal left all pages immediately usable. |
| A2 BIRCH and forced SQL, `0474f40` vs `437c6e0` | [Four ordered workflow rows](evidence/additional-runs.json): deployed 0/2 ledger, 2/2 SQL; patched 1/2 ledger, 1/2 SQL. The subsequent [matched SQL matrices](evidence/resize-sql.json) isolate cold vs conditioned behavior across both transports. | Loose historical ledger scorer accepted label/product/tool-output substrings; a passing retry is not first-attempt success. No proof of candidate-only SQL regression. |
| Cold retrieval controls, `0474f40`; patched AL/AV, `437c6e0`; instrumented TL/TV, `86d0935` | [BIRCH and held-out CEDAR](evidence/prefill.json); [AL/AV and TL/TV, including late-depth samples](evidence/additional-runs.json). AL failed ledger and SQL; AV passed both. TL and TV failed the ledger despite passing SQL. | Instrumented time is diagnostic. Elapsed time on a failed task is not time to a correct answer. |
| Approval pressure and actual agent pilots, `0474f40` | [Approval replay, tool reliability and service baseline](evidence/earlier-runs.md); [JUNIPER/LARCH/BIRCH rows](evidence/additional-runs.json). Approved approval bypass and proposed title bypass are separate. | Synthetic replay did not recover the original prompt or identify its first differing token. Three distinct ledgers are not three repeats of one input. |
| B — title, `0474f40` | [B3 matched arms](evidence/title-B3.json) and [actual title helper excerpts, fixture assertions and results](evidence/title-fixture.md). B1 stopped at the port guard; B2 timed out during startup. Neither measured a title. | Neither a private route nor a mocked response verifies current deployment. The separate research deployment helper was not available for publication. |
| C/D/E, `0474f40` | [Scheduler and target reader](evidence/source-audit.md); [drafter and verifier](evidence/verification-rows.md). Planner counts and source-level geometry only. | No physical DMA saving, valid-row logit parity or measured padding saving. The proposed two-fragment reader is distinct from the closed same-workgroup hypothesis. |
| Coding calibration and screens, `0474f40` | [Per-edit rows](evidence/coding.json): 0/4 short edits passed at the output cap. All eight warm edits passed their code checks, but none returned a valid approval. The cold 58K stratum qualified independently; all 12 screening edits passed. | No short/warm SLO or broad winner. Do not discard failures or substitute cold measurements for warm performance. |

## Private material and pending tests

The 119-member return ZIP was checked against its internal SHA-256 manifest. Public extracts expose scores, token counts, state transitions and timings by run; the public source permits inspection of the pager, verifier, and two changes. Raw prompts, rendered histories, transcripts, complete server logs, resolved local profiles, routing priors, weights and workstation metadata remain private. The extracts do not permit bit-for-bit session replay or identify hidden logits, physical copy lifetimes or the original snapshot victim. The build record explicitly distinguishes source equivalence from binary identity.

**Not run or not qualified:** active-route title wire check; atomic reserve-floor repair; approval-time shrink guard comparison; calibrated sustained warm coding; matched proposal/equal-residency attribution and 2,048-output crossover; new early/middle/late near-limit quality suite; mixed concurrency soak; offline two-fragment compile and numerical checks. No combined resize/tiles promotion, shared-default or 262K claim. See the decision owners’ acceptance criteria below.

## Next decisions

| Off-card gate | Run and evidence | Disposition |
|---|---|---|
| #4 direct V reader | [qf4-20261129-a / -b](evidence/runbook-compile.md) | Reject this candidate: compiler-reported VGPR spills increased from 1 to 133. No GPU trial. |
| #2 coding approvals | [warm-contract-v2-offcard-01](evidence/runbook-coding.json) | Eight archived approvals exhausted 24 tokens without visible output. Frozen v2 scorer passed its CPU tests. An actual warm v2 approval is required before comparing policies. |
| #5 title | [title-cpu-47e2c21ce74a](evidence/runbook-title.json) | Installed caller passed on an isolated local profile and mocked transport. The active default is hosted, without a local title pin. Neither active-route gate is cleared; not shipped. |

**Historical checkpoint `P0-20261129-0611-EST` — superseded by the integration update above.** At that checkpoint the evidence and build PRs were still open drafts against `9be9d27`. Reuse the archived build and smoke evidence; do not treat it as a new GPU test or deployment approval.

### Current issue gates · 2026-11-29

Systems coordinates engineering and GPU scheduling. The issues below had no GitHub assignees when checked; the named coordination role is not a GitHub assignment. The reserved GPU order remains [#1 → #3 → #2](https://github.com/lrob4598/SmallTide/issues/4#issuecomment-7255107237), subject to a newer Systems decision.

| Issue | Current result and next gate | Evidence |
|---|---|---|
| [#1: KV admission](https://github.com/lrob4598/SmallTide/issues/1) | Candidate passed 20/20 CPU admission tests and 29/29 model-library tests; baseline passed 7/20 admission tests. At the latest local checkpoint it was uncommitted: freeze it, then independently review and run full-workspace and candidate tool-call checks against that exact revision before hardware. Hardware qualification, rollback qualification and rollout approval are separate and remain open. | [CPU gate and limitations](https://github.com/lrob4598/SmallTide/issues/1#issuecomment-7255213752) |
| [#2: warm coding](https://github.com/lrob4598/SmallTide/issues/2) | Off-card scorer checks passed; obtain a valid approval on the actual warm fixture before comparing policies. | [Coding off-card gate](evidence/runbook-coding.json) |
| [#3: shrink guard](https://github.com/lrob4598/SmallTide/issues/3) | Measure request-time shrink eligibility and price the approval and resumed turn together in a Systems-coordinated GPU window. | [Prior approval and agent evidence](evidence/earlier-runs.md) |
| [#4: direct V reader](https://github.com/lrob4598/SmallTide/issues/4) | The candidate failed the compiler spill gate and was removed from the GPU queue. Closing the issue requires owner confirmation that the rejected candidate exhausts its scope. | [Compile gate](evidence/runbook-compile.md) |
| [#5: title bypass](https://github.com/lrob4598/SmallTide/issues/5) | The installed caller passed in an isolated profile with mocked transport. Verify a valid title request and `cache_prompt: false` on the actual active local route before considering it shipped. | [Isolated profile gate](evidence/runbook-title.json) |

The next engineering and GPU gates are coordinated by Systems; no hardware reservation or rollout is asserted here.

1. [Reserve-floor admission](https://github.com/lrob4598/SmallTide/issues/1): refuse before changing mappings, free pages, lost flags or expert capacity.
2. [Warm sustained coding](https://github.com/lrob4598/SmallTide/issues/2): repair approval calibration, then compare seconds through passing tests and p95 gaps.
3. [Approval-time shrink guard](https://github.com/lrob4598/SmallTide/issues/3): change only request-time shrink eligibility, price approval and resumed turn together.
4. [Two-fragment V reader](https://github.com/lrob4598/SmallTide/issues/4): compile first; spills or inadequate occupancy stop the proposal.
5. [Title deployment check](https://github.com/lrob4598/SmallTide/issues/5): one valid active local title with boolean `false` on the wire. Rollback removes only that title override.

The JSON extracts above are numeric or categorical selections, not raw prompts or transcripts. This public packet supports decision review, not bit-for-bit replication of private sessions.
