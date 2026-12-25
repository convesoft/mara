---
title: Run each performance test in one build on a full CI run
status: in-progress
type: task
discovered_from: mara-xfx1cp
created_at: 2026-12-25T15:09:34Z
---

## Goal

Shorten the Native shards of a full CI run by not running the same performance tests in two builds.

## Context

A full run executes 28 tests of the binary `mara::performance` twice on each architecture. The Native shards run them from the debug build and the Release job from the optimized build. In run 51796162084 they took 181 s of the 1,255 s of test time of the three x64 shards. None of the 28 has an expectation that depends on the build.

The maintainer approved on 2026-12-25 that a full run executes them once, in the optimized build. A test that only the debug build has stays in the debug run.

Deferred until 2026-12-25, because the change shortened no run while Hosts was the slowest job of each architecture. The maintainer asked on that day to start it. The reason no longer holds since `2a419e92` (mara-c9qhw0):

- A full run has 14 jobs. The Native jobs 1 and 4 are among the slowest on x64, with medians of 123 s and 121 s in five reruns of run 51817385871.
- In run 51815485249 the binary `mara::performance` took 162 s of the 398 s of test time of `native-x64-1`, and 109 s of the 340 s of `native-x64-4`. The three longest tests are `work_counters::cold_counts` (40 s), `work_counters::hub_counts` (39 s) and `work_counters::moved_hub_fix_counts` (33 s).

Touches ADR-CI-CHECKS and ADR-COUNTERS-GATE-PULL-REQUESTS.

## Tried and ruled out

The branch `ci/performance-tests-once` (head `70870541`, not merged) excludes from the Native shards every module of the binary except `warm` and `warm_code`, which exist only in debug builds. With that filter a full run executes 1,070 tests, each in one job, against 1,069 with 28 of them twice before. An independent review confirmed the counts.

The branch guards the filter with a test that reads the Rust sources as text. Two reviews each found edits that pass that test and take tests out of every job:

- `#[path = "warm_code.rs"] mod code_warm;`, and a `cfg_attr` with a longer condition that ignores a test in the optimized build. Both fixed on the branch.
- `#![cfg(debug_assertions)]` inside an inline `mod tests`, and a comment after `#[test]` before a `cfg_attr(not(debug_assertions), ignore)`. Both still pass.

So a check that reads the sources is ruled out. Also ruled out:

- A nextest profile for the shards. It would restate the complement of `ci-functional`, which could then lose a new binary.
- Comparing the two builds in one job. No job builds both, and a second build of the dependencies takes minutes.
- `checks.yml` as an Nx input of `mara:test`, which the branch adds for its guard. After any workflow edit, `test:affected` selects all of `mara`'s tests until the coverage baseline is refreshed.

## Tasks

- [ ] Let the Native and Release jobs each report the tests that their build has and that they run, and let the required check compare the two
- [ ] Show that each of the four edits above fails that comparison
- [ ] Measure the Native shards on five full runs per side
