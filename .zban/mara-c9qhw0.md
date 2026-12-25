---
title: Shorten Hosts, the slowest job of a full CI run, without more jobs
status: todo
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

GitHub's Team plan allows 60 concurrent jobs for $4 per user a month. With it the 14 jobs are an option.

## Tasks

- [ ] Measure the unit-test part of the Hosts job and what each Native job would gain
- [ ] Move it, show with `cargo nextest list` that every test of the Hosts and Native jobs still runs in exactly one of them, and measure five full runs per side
