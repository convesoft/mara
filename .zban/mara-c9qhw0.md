---
title: Shorten a full CI run by spreading it over 14 jobs
status: in-progress
type: task
discovered_from: mara-xfx1cp
created_at: 2026-12-25T15:37:09Z
---

## Goal

Cut the wall time of CI at least 2x. After mara-xfx1cp, mara-h0nty1 and mara-t3fpwr a full run takes 194 s against 295 s, which is 1.5x. This issue covers the job that now sets the wall time. It touches ADR-CI-CHECKS.

## Context

Medians of five reruns of run 51796333938, which has the three changes, in seconds per job:

| Job | x64 | arm64 |
| --- | --- | --- |
| Hosts | 179 (125 to 198) | 153 (124 to 163) |
| Native, three jobs | 117 to 144 | 103 to 118 |
| Release | 107 | 94 |

Hosts runs the unit tests of every crate, then the builds of the hosts, then the tests of `mara::hosts`, the npm tests, project validation and zban, in one Nx run of 130 s on x64.

Tried while working on mara-xfx1cp: 14 jobs for a run, with the unit tests in a job of their own and the hosts tests in two (run 51794411759). The wall time was 173 s in both counted reruns (169 and 177), without the early builds and the toolchain cache. A third rerun failed on mara-04tvc3. The Hosts jobs took 96 to 114 s and the job of the unit tests 97 to 107 s. Not kept, because two concurrent runs would then need 28 of the 20 concurrent jobs of the organization's plan.

Not tried: the Native jobs compile every test binary of the workspace already, because their command names `--workspace`. They could run the unit tests in their partitions, so that Hosts keeps only what needs its builds. Whether the three Native jobs then stay below Hosts is not measured.

If all five jobs of an architecture took the same time, each would take about 133 s on x64, from the sum of the medians above. So the most that moving work between 10 jobs can reach is a wall time of about 155 s (inferred).

The maintainer moved the organization to GitHub's Team plan on 2026-12-25, which allows 60 concurrent jobs, and approved 14 jobs for a run. Each architecture gets two Hosts jobs, four Native jobs and one Release job, and the unit tests of every crate move from Hosts to the Native jobs.

## Tasks

- [x] Spread a full run over the 14 jobs and give the npm tests, project validation, zban and the doctests one job each
- [x] Show with `cargo nextest list` that every test of the debug build still runs in exactly one job
- [ ] Measure five full runs per side

## Built, not yet measured on GitHub

Seven jobs on each architecture: `hosts-<arch>-1..2`, `native-<arch>-1..4` and `release-<arch>`. The first Hosts job validates the project and checks zban, the second runs the npm tests beside its host tests, and the first Native job runs the doctests.

`cargo nextest list` with the commands of the workflow, compared with `main` at `10968159`:

| Layout | Hosts | Native | Total |
| --- | --- | --- | --- |
| `main` | 377 | 243, 218, 228 | 1,066 |
| This change | 5, 5 | 265, 285, 253, 253 | 1,066 |

Both sets are the same and no test runs twice. The steps of both Hosts jobs and all four Native jobs, taken from the workflow, pass locally. From an empty build directory, Nx's build of `mara-wasm` waits for the lock of the early build and then compiles nothing. Hosts and Native build the same 386 files of registry dependencies, so the first Hosts job still saves a cache that fits the Native jobs. 20 edits of the workflows and the nextest filter each fail `ci-jobs.test.ts` or `ci-early-builds.test.ts`.

Ruled out:

- The npm tests after the host tests of the second Hosts job. On four cores the two take 37 s and 42 s, and beside each other 42 s.
- The npm tests in the first Hosts job, which runs `library_timing` with its limit of 200 ms.
- The nextest command of Hosts without `--test hosts`. It would compile every test binary of the workspace.

## Review of `0e5c9ca5`

An independent review found two defects, both fixed in the next commit.

- The second Hosts job had native Soufflé only from the cache. `mara:test` and `mara:validate` built it before, and neither runs there now. With `target/souffle-2.5` moved away, the tests of part 2 fail, the library and browser tests among them. Each Hosts job of a full run now runs `cargo-workspace:souffle` before its tests.
- The workflow tests compared the commands and not the conditions of their steps. A condition that skipped one Native part, gave the other scopes to the second Hosts job or ended the first one after validation passed all of them. The tests now compare each condition and every line of the two scripts up to the tests. 10 such edits each fail a test (`mutate-conditions.py` in the session's scratch directory, not kept).
