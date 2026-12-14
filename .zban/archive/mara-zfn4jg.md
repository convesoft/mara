---
title: library_timing can exceed its 200 ms event-loop gap under parallel CI load
status: done
type: bug
parent: mara-qzp1gd
discovered_from: mara-vfkgbs
created_at: 2026-11-25T18:30:35Z
closed_at: 2026-12-14T10:06:54Z
---

`mara::hosts library_timing` failed once on `main` push CI run 45670123918 (`Checks (ubuntu-22.04-arm)`, job `139402812770`) with `AssertionError: the event loop waited 270.32206499999995 ms (noDaemon true)` (limit 200 ms; passed in 5 prior arm64 runs and on rerun).

Likely causes to investigate and fix:
- `crates/mara/tests/hosts/node/library/timing.test.mjs` starts a fresh Node child process (`library-child.mjs`), starts the 10 ms interval timer, and immediately calls `client.run("project_validate", ...)` as the very first call — so `packages/mara-npm/lib/index.js` runs synchronous `process.dlopen` on the large unstripped debug `libmara_node.so` inside the timed window.
- `library_timing` also runs inside `mara:test` concurrently with 629 other nextest tests on a 4-core runner.

- [x] Measure first, middle and settle gaps on `ubuntu-22.04-arm` and investigate the 270 ms delay. The original phase is unidentifiable from the saved log.
- [x] Fix the test or addon loading without loosening the 200 ms event-loop limit in `library_timing`
- [x] Local checks pass

See REQ-NODE-LIBRARY.

## Decisions made

- Run `mara::hosts library_timing` last and reserve all nextest threads for it so the other tests can run in parallel until they finish. Keep the first call in each fresh process inside the 200 ms check, including addon loading. See ADR-NODE-VALIDATION-TIMING and REQ-NODE-LIBRARY.
- Print the synchronous part of `run`, the first gap, longest middle gap and settle gap in both modes, even on success. The synchronous part is included in the first gap.

## Measurements

The [original ARM job](https://github.com/convesoft/mara/actions/runs/45670123918/job/139402812770) recorded only the maximum. It does not identify which phase exceeded 200 ms. Neither the local tests nor the [instrumented ARM job](https://github.com/convesoft/mara/actions/runs/49258666006/job/151546745267) reproduced that delay.

On ARM at `0194df5`, `library_timing` ran last of 634 cases. Both calls took over two seconds. The longest gap in each was between callbacks.

| Mode | Sync (ms) | First (ms) | Longest middle (ms) | Settle (ms) |
| --- | --- | --- | --- | --- |
| Embedded | 5.02 | 9.53 | 11.13 | 7.04 |
| Daemon | 5.22 | 9.42 | 10.14 | 9.81 |

On x86_64 with Node 26.15.0, five pairs of runs alternated between the base schedule and isolation on CPUs 0 to 3 with four nextest threads. Both used the same instrumented debug test and three other cases, `browser_corpus_programs`, `browser_limits` and `browser_programs`. All 20 cold validations reached the two-second limit and passed the routing and diagnostic checks.

| Schedule and mode | Median first, middle, settle (ms) | Median longest (range in ms) |
| --- | --- | --- |
| Parallel embedded | 9.82, 13.05, 3.85 | 13.05 (11.12 to 26.11) |
| Isolated embedded | 9.44, 10.16, 4.57 | 10.18 (10.09 to 10.49) |
| Parallel daemon | 10.14, 11.68, 5.05 | 11.68 (10.52 to 12.12) |
| Isolated daemon | 10.08, 10.09, 4.91 | 10.20 (10.09 to 10.20) |

The longest synchronous call took 5.71 ms. No local run reproduced the ARM failure.

## Local checks

`pnpm run checks:fast` and `berth --exclusive pnpm run checks` passed. The log shows `library_timing` last of 634 Mara tests and reports both modes. All 32 release performance tests passed. Mara found nothing to fix, schema and project validation passed, and the enforcement map lists four checks for REQ-NODE-LIBRARY.

## Summary of Changes

Isolate the cold validation test from other nextest cases and print each phase on every run. Keep the 200 ms limit and include addon loading. Both required CI jobs passed at `0194df5`. The measurements do not establish the cause of the historical failure. See REQ-NODE-LIBRARY and ADR-NODE-VALIDATION-TIMING.
