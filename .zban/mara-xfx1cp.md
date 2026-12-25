---
title: Halve the wall time of a full CI run by spreading its tests over more runners
status: in-progress
type: task
priority: high
created_at: 2026-12-25T13:26:21Z
---

## Goal

Cut the wall time of CI at least 2x. This issue covers the full run, which every push to `main` and about half of the pull requests get.

## Context

Measured on `main` at `11355cbd` (run 51789180664, x64). The two functional jobs set the wall time, and each is bound by the four cores of its runner.

| Job | Setup | Build | Tests | Total |
| --- | --- | --- | --- | --- |
| Native | 23 s | 16 s | 136 s for 427 tests, 969 s of test time | 175 s |
| Hosts | 33 s | within the run | 118 s for one `nx run-many` | 156 s |
| Release | 23 s | within the run | 69 s | 92 s |

The organization is on the Free plan, which allows 20 concurrent jobs. The last four days reached that limit.

Touches ADR-CI-CHECKS, which names two functional shards per architecture.

## Tasks

- [ ] Split the native tests over hash partitions, so that every test stays in exactly one shard without a list to maintain
- [ ] Leave on Hosts only the tests that need its browser and Node setup
- [ ] Keep both required check names and require every shard explicitly
- [ ] Measure at least five full runs per side, alternated with the unchanged configuration
- [ ] Update ADR-CI-CHECKS and the Continuous integration section
