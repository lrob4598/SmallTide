# Apollo qualification

Use the public fork `lrob4598/SmallTide` for source pushes. Keep run artifacts, local profiles,
fixtures and credentials on Apollo. A source push does not change the installed service or
approve a production rollout.

## Build and verify the candidates

Freeze separate commits for the admission-only candidate (G2) and the admission plus
request-time shrink guard candidate (G3). Use separate worktrees and target
directories so the artifacts can coexist. Save one fresh evidence directory per invocation.
Run these commands from the corresponding clean candidate worktree, with the parent of
`$evidence` already created:

```sh
scripts/apollo-preflight.sh admission "$evidence" "$target"
scripts/apollo-preflight.sh verify "$evidence" "$target"
```

For G3 run the same commands, using `shrink` in place of `admission` on the first command.
G1 requires both manifests. Each manifest binds the candidate kind to the Git commit, Cargo
lockfile and release executable. The manifest appears only after all required test suites
and the release build succeed. Verify it again before starting a candidate. Keep the
archived lockfile and logs with the evidence. A previously generated lockfile can be
copied into the worktree before building to reproduce the dependency resolution.

## Hardware sequence

Qualify in order G2 → G3 → G4 during a Systems reservation. Use the registered
`local-inference-rx9070xt.lock`, confirm zero KFD clients and record idle VRAM before running.
Treat an unavailable probe as unknown. Stop and reap only the server started by the
harness and verify KFD clients and VRAM again before releasing the reservation.

- **G2.** Verify the admission-only manifest. Compare pre-refusal and post-refusal
  free pages, NVFP4 and MXFP8 slots, lane mappings and lost flags. Require 1,280 free pages
  and 256 NVFP4 slots at the reserve floor. Verify feasible grow and reclaim, and rehearse
  rollback to the pinned `0474f40` reference in isolation. Stop on a mismatch
  or missing required evidence.
- **G3.** Verify the shrink manifest. Use fresh equivalent warm state for each trial and
  compare guard off/on in A/B then B/A order. Score the approval and first resumed turn
  together. Freeze the TTFT, p95 streaming-gap and expert-hit-rate limits before
  timing. Recommend the guard only if both pairs improve within those limits with
  correct output. The guard applies to cache-bypass requests when enabled.
- **G4.** Keep the existing warm-approval harness on its pinned `0474f40` local/adaptive
  baseline with the guard off. Require a valid live 58K approval before the warm matrix.
  In the balanced `local:on`, `local:w4`, `all:on` comparison, keep the shrink setting fixed.
  Prefer an alternative only if correct within the frozen limits and at least 5% faster
  end to end than `local:on`. Stop before the matrix on a failed approval.
- **G5.** Qualify experimental resize separately after G2 passes. Verify refusal invariants
  and round-trip slot recovery on the combined candidate before rollout review.

For timing decisions, traces above 8% wall-time overhead are diagnostic. Keep run IDs,
candidate hashes, actual counters, verdicts (including skipped gates) and rollback evidence.
The off-card script runs only G1. Live G2–G4 automation still requires adapters that
capture and score the required evidence.
