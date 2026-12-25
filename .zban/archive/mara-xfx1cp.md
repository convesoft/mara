---
title: Halve the wall time of a full CI run by spreading its tests over more runners
status: done
type: task
priority: high
created_at: 2026-12-25T13:26:21Z
closed_at: 2026-12-25T15:37:23Z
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

- [x] Split the native tests over hash partitions, so that every test stays in exactly one shard without a list to maintain
- [x] Leave on Hosts only the tests that need its browser and Node setup
- [x] Keep both required check names and require every shard explicitly
- [x] Measure at least five full runs per side, alternated with the unchanged configuration
- [x] Update ADR-CI-CHECKS and the Continuous integration section

## Summary of Changes

A full run starts three Native jobs for each architecture. Each runs a third of the tests that need only native Soufflé and the Rust workspace, chosen by `--partition hash`. Hosts keeps the tests that need its builds. Each required check names its five jobs and requires `success` of every one. Changes ADR-CI-CHECKS.

The 2x of the goal is not reached. This change gives 1.41x, and 1.52x with mara-h0nty1 and mara-t3fpwr.

Measured with reruns alternated between the sides. A rerun counts when it passed and no job waited more than 30 s for a runner. Wall time is from the request of the rerun to the end of the required checks.

| Configuration | Run | Reruns | Wall time, median (range) | Runner time | Slowest job |
| --- | --- | --- | --- | --- | --- |
| `main` at `11355cbd` | 51792158849 | 5 | 295 s (232 to 313) | 1,087 s | Native x64 in 4 |
| Three Native jobs | 51796162084 | 5 | 209 s (199 to 238) | 1,369 s | Hosts in 5 |
| With the early builds and the toolchain cache | 51796333938 | 4 | 194 s (168 to 217) | 1,172 s | Hosts in 4 |

The measured head ran the three jobs from a matrix. The final head names them and runs the same commands, because a matrix reports one result for all its jobs.

Proof: `pnpm run checks:fast` exits 0 on `403134c5`. `cargo nextest list` with the commands of the workflow gives Hosts 377 and Native 689 tests, 1,066 together, each in one job. `ci-jobs.test.ts` fails for a job missing from a required check, a repeated or missing part, a wrong count of parts and a step that drops the partition. Two independent thermo-nuclear reviews, and a third of the fixes, cleared `403134c5`.

Ruled out:

- Two shards balanced by whole test binaries. One runner ran five binaries with 969 s of test time in 136 s, and no assignment of binaries to two runners could shorten the longer one below that.
- One matrix job for the shards. [A matrix can report success](https://github.com/orgs/community/discussions/211624) for a job that no runner took.
- Partitions by count or by slice. They differ from hash only in where three long tests land, 70 to 81 s for the slowest shard by prediction.
- 14 jobs for a run. Filed with its measurements as mara-c9qhw0.
- Faster runners for x64. Filed with the trial as mara-4kq60p.

Also filed: mara-04tvc3, a hosts check that failed once during the measurements, and mara-f8q0w3, the deferred single run of the performance tests.
