---
title: Keep the grammar tests on their daemon under parallel load
status: done
type: bug
discovered_from: mara-332wqc
created_at: 2026-12-14T09:57:12Z
closed_at: 2026-12-14T13:32:31Z
---

The code tests for REQ-SAME-RESULT-ON-EVERY-HOST must verify that the daemon served the request they compare with direct mode.

On Linux arm64 at 61a51d4 with the browser worker fix, `pnpm run checks:fast` failed in `Daemon::compare` in `crates/mara/tests/code/main.rs`. The daemon status reported zero served requests. The missing grammar case expected two, the damaged grammar case expected three, and `renames_markers_and_nothing_else_with_grammars` expected five. The same suite passed with `NEXTEST_TEST_THREADS=3`. The cause is unknown.

- [x] Determine why the request count drops to zero during the parallel run.
- [x] Keep the check that each request increments the count and verify all three cases at default concurrency.

## Summary of Changes

On Linux arm64 at 510a66f, I paused the three nextest processes between their direct and daemon calls and ran the uncached Nx validation target. Cargo replaced `target/debug/mara` with a different build. Each runtime directory gained a second socket and PID. The first call for the new build ran in-process, so status reported zero instead of 2, 3 and 5.

The same overlap with the workspace build kept the executable and all three daemon PIDs. All three tests passed at default concurrency, both in that experiment and in `pnpm run checks:fast`. After merging bdaf0f4, schema and project validation, zban check and pnpm run checks passed, including 642 Mara tests and 33 release performance tests. The enforcement map links `Daemon::compare` to REQ-SAME-RESULT-ON-EVERY-HOST.

## Decisions made

- Select `--bin mara` in `mara:validate` to resolve the same workspace features as nextest. Package selection changed the features of `syn` and `rustc-hash`. See ADR-NX-RUST-TASKS.
- Check the PID from `daemon start` on every comparison alongside the exact increase of one in `served`.
