---
title: Shorten the setup that every CI job runs before its own work
status: in-progress
type: task
discovered_from: mara-c9qhw0
created_at: 2026-12-25T17:29:03Z
---

## Goal

A full CI run in at most half of the 295 s it took on 2026-12-25 before the CI changes, so in 147 s or less. Implements ADR-CI-CHECKS.

## Context

With 14 jobs (mara-c9qhw0) a full run takes 154 s (145 to 198), the median of five reruns of run 51817385871. No single job bounds it any more. On x64 the medians are Hosts 119 and 125 s, Native 123, 98, 103 and 121 s and Release 116 s. The longest job of a rerun took 137 s (median). The first job starts 6 s after the request and the last one 10 s after it (10 to 17 s). The required check ends 9 s after the last job (7 to 10 s).

So another job of one kind shortens a run by little. What every job shares is the setup before its own work. From the start of a job to the start of its own step, in seconds, median (range) of those five reruns:

| Kind | x64 | arm64 |
| --- | --- | --- |
| Hosts | 41 (35 to 52) | 32.5 (25 to 90) |
| Native | 24 (17 to 48) | 23.5 (14 to 28) |
| Release | 29 (23 to 38) | 24 (22 to 28) |

One Hosts job on x64 (attempt 4) spent 40 s there. The runner took about 2 s to start the job, and the steps took 38 s:

| Step | Seconds |
| --- | --- |
| Checkout | 2.3 |
| Restore the Rust toolchain | 4.9 |
| `pnpm/action-setup` | 5.7 |
| `actions/setup-node` | 2.3 |
| cargo-nextest and cargo-hakari | 1.1 |
| `pnpm install --frozen-lockfile` | 3.8 |
| Restore Cargo's build directories | 5.7 |
| Restore Soufflé and its WebAssembly module | 3.2 |
| Host prerequisites, with the grammars and Chromium | 8.7 |

A Native or Release job skips the last row and the WebAssembly module. After the setup a Native job built its tests for 14 to 28 s before the first one ran (run 51815485249, one run).

Not tried:

- One cache entry for pnpm, Node and `node_modules` in place of three steps.
- A container image with the toolchains, built when their pins change. A job on a GitHub runner pulls the image on every start, so measure the pull before building anything.
- Splitting Release on x64, 116 s, into lint with the WebAssembly checks and the optimized tests.

Larger runners are ruled out by mara-4kq60p.

## Tasks

- [ ] Measure each idea on one job before changing all of them, with five reruns per side
- [ ] Keep `.github/actions/setup` usable by the release workflow, which restores no cache
