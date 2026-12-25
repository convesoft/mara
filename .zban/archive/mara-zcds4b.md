---
title: Decide whether a full CI run still needs the debug run of the performance binary
status: done
type: task
discovered_from: mara-xfx1cp
created_at: 2026-12-25T14:15:47Z
closed_at: 2026-12-25T14:49:40Z
---

## Goal

Shorten the Native shards of a full CI run by not running the same performance tests in two builds.

## Context

A full run executes the binary `mara::performance` twice on each architecture. The Native shards run it from the debug build, and the Release job runs 31 of its tests from the optimized build.

In run 51796162084 on x64 the debug run of this binary held the three longest tests of the Native shards: `work_counters::cold_counts` 43 s, `work_counters::hub_counts` 36 s and `work_counters::moved_hub_fix_counts` 25 s. The binary accounts for about 30% of the test time of the Native shards, measured as the sum of its tests' durations in run 51789180664.

## Question for the maintainer

Do the work-counter tests need the debug build in a full run, or does the optimized run of the Release job prove the same counts?

Recommendation: keep in the debug run only the tests that the optimized run skips, if the counts do not depend on the build profile. The author of the tests should confirm that first. The estimated saving is about 25 s of the slowest Native shard, inferred from the durations above and not measured.

Which tests a full run must execute is the maintainer's decision (ADR-CI-CHECKS).

## Tasks

- [x] Maintainer decides
- [x] If accepted, exclude the duplicated tests from the Native selection and check that every test still runs in one job

## Decision

The maintainer approved this on 2026-12-25: on a full run, exclude from the Native shards exactly the tests that the Release job runs, so that each of them runs once, in the optimized build. A test whose behavior depends on the debug build stays in the debug run.

## Summary of Changes

On a full run the Native shards run only the modules `warm` and `warm_code` of `mara::performance`, which exist only in debug builds. The Release job runs the others from the optimized build. Implements ADR-CI-CHECKS.

- 28 of the 31 tests of the Release job also ran in the Native shards. The other three check a release build, and a debug build ignores them. None of the 28 has an expectation that depends on the build, and they pass in both.
- With `cargo nextest list`, a full run now runs 1,070 tests, each in one job: Hosts 377, Native 661 (232, 210 and 219) and Release 32, which includes the new check. The 23 tests that no job runs were ignored before too: 18 CPU growth tests, three 64× tests, the reference budgets and the catalog test against real repositories.
- The 28 tests took 181.1 s of the 1,255.5 s of test time in the x64 shards of run 51796162084: 70.0, 95.7 and 15.4 s. The effect on the elapsed time of a run is not measured.
- `builds::the_native_shards_run_exactly_the_debug_only_modules` fails when the shards' filter and the debug-only modules differ. `ci-jobs.test.ts` pins both commands and the filter of the `ci` profile. Both failed with the exclusion removed.

Proof: `pnpm run checks:fast` exits 0, and `cargo nextest run --locked --release --package mara --test performance --profile ci` passes 32 of 32.

Ruled out:

- A nextest profile for the shards. It would restate the complement of `ci-functional`, which could then lose a new binary.
- The check of the debug-only modules in `ci-jobs.test.ts`. A pull request that changes only performance tests does not run it.
- Comparing the lists of both builds in CI. No job builds both.

### After the review

- The guard now takes each module's name from its `mod` declaration, with any `#[path]`, and rejects every `cfg_attr` on `debug_assertions` that adds `ignore`, except the plain `cfg_attr(debug_assertions, ignore)` of the tests that need the optimized build. Before, a renamed module and a longer `cfg_attr` condition passed it.
- The guard reads the text of the sources. It cannot see a test or a condition that a macro generates.
- `checks.yml` is an input of `mara:test`, and `nextest.toml` one of `mara-npm:test`.
