# Apollo public build: source comparison and verification

Reviewed November 29, 2026. This is the source-build PR; [PR #6](https://github.com/lrob4598/SmallTide/pull/6) remains the engineering record. Neon and Codex: start with the [reconciled Apollo evidence index](https://github.com/lrob4598/SmallTide/blob/73e882622d1df79357098c4b08839dd6cee4dd2c/docs/apollo/STATUS.md) for tested revisions, failed and incomplete trials, and pending decisions.

## What is identical, and what is not

The public build commit [`955fd49be243e82837d0b9c1179fa3df795cf81b`](https://github.com/lrob4598/SmallTide/commit/955fd49be243e82837d0b9c1179fa3df795cf81b) applies the reviewed change to actual Rust source on upstream `9be9d27bee08a1372c1d5e53592e9914efb6c6bb`. Its full tracked Git tree is `03c7e1cb022c2b53c0c56448b9582e46ca87a39b`, identical to the deployed Apollo commit `0474f40f252800ea9dbe7df6ed178ee6d5de2558`. This compares every tracked input, including HIP kernels, not just the changed file. The commit IDs differ because the public commit was created independently; no private history was pushed. This PR’s later README and build-record changes are documentation only.

The public [experimental resize commit](https://github.com/lrob4598/SmallTide/commit/57219ff7c320412811b8c5924ccf1af54cff5256) independently reproduces the full tracked tree of private `437c6e0ac24a6da385f01378d66e9a8185511c21`. It is not included in the build PR. [Reserve-floor issue #1](https://github.com/lrob4598/SmallTide/issues/1) stays open.

## Fresh public clone

On Apollo, cloned the public build branch over HTTPS with no existing target directory. The checkout was clean at `955fd49`. Rust 1.100.1; ROCm hipcc 7.16.0; RX 9070 XT target `gfx1201`. Cargo used locally cached dependencies, **not** the deployed build output. Commands run from the fresh clone:

```sh
export SMALLTIDE_HIP_ARCH=gfx1201 CARGO_TARGET_DIR="$PWD/target"
cargo build --offline --release -p smalltide-cli
cargo test --offline --release -p smalltide-cli loop_detect_tests
```

Build passed; all four loop-detector tests passed, including `repeated_sql_placeholders_in_tool_json_do_not_trigger_loop` and the outside-tool loop checks. The [README](../../README.md) omits `--offline` for first-time builders. The generated Cargo.lock matched the deployed checkout (SHA-256 `1d0a7b6491f0a7fbfa2d51f79d045dd34ed6681eb178b76d9d8deb5db2954056`). It is not tracked upstream, so future dependency resolution is not pinned by this commit.

The fresh executable SHA-256 was `d8ec84bc8d4f6b95a1c5c36722b0c3579a0cb7e8f09dcbc6fb27bf4e322af15f`; the deployed artifact was `05053da826d312ab101dff370b724224dc717d79bcaf002758d033dea4cf4494`. This is source parity, **not** bit-identical executables. The historical compiler environment is not established as identical. Weights, packed experts, live profiles, routing state and caches are external to Git. Setup/download on an empty workstation was not tested. No production binary was replaced.

## Which result belongs to which revision?

- **Historical deployed `0474f40`:** the retained forced-32 regression captures returned the expected structured call and complete SQL in streaming and nonstreaming modes. This fixes a repetition-detector false positive, not malformed JSON in general. In [matched subsequent SQL trials](https://github.com/lrob4598/SmallTide/blob/cc68d74d715e16cb45e9c0e12747785a62509bef/docs/apollo/evidence/resize-sql.json) the same build failed 4/4 cold and passed 4/4 after conditioning. Conditioning is a distinction between those runs, not a requirement for the source fix.
- **Historical benchmarks, also `0474f40`:** [L1/L2 and V1/V2](https://github.com/lrob4598/SmallTide/blob/cc68d74d715e16cb45e9c0e12747785a62509bef/docs/apollo/evidence/prefill.json) are the source of the near-128K numbers in the README. They do not measure throughput on the new executable.
- **Public `955fd49`: partial smoke, not a release pass or benchmark.** Before the run was stopped, two sequential forced-32 requests were scored on the new binary. The first (nonstreaming) ended with `stop` and failed the structured-call check; the second (streaming, same server) returned a valid `write_file` call and the exact 32-placeholder SQL. No returned tool was executed. The server was intentionally stopped during the subsequent conditioning request; the client observed a disconnect. There was no completed conditioned result, no further GPU rerun and no controlled comparison of transport modes. No release is tagged by this PR.
