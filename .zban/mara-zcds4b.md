---
title: Decide whether a full CI run still needs the debug run of the performance binary
status: in-progress
type: task
discovered_from: mara-xfx1cp
created_at: 2026-12-25T14:15:47Z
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
- [ ] If accepted, exclude the duplicated tests from the Native selection and check that every test still runs in one job

## Decision

The maintainer approved this on 2026-12-25: on a full run, exclude from the Native shards exactly the tests that the Release job runs, so that each of them runs once, in the optimized build. A test whose behavior depends on the debug build stays in the debug run.
