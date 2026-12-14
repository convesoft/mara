---
title: Keep the grammar tests on their daemon under parallel load
status: in-progress
type: bug
discovered_from: mara-332wqc
created_at: 2026-12-14T09:57:12Z
---

The code tests for REQ-SAME-RESULT-ON-EVERY-HOST must verify that the daemon served the request they compare with direct mode.

On Linux arm64 at 61a51d4 with the browser worker fix, `pnpm run checks:fast` failed in `Daemon::compare` in `crates/mara/tests/code/main.rs`. The daemon status reported zero served requests. The missing grammar case expected two, the damaged grammar case expected three, and `renames_markers_and_nothing_else_with_grammars` expected five. The same suite passed with `NEXTEST_TEST_THREADS=3`. The cause is unknown.

- [ ] Determine why the request count drops to zero during the parallel run.
- [ ] Keep the check that each request increments the count and verify all three cases at default concurrency.
