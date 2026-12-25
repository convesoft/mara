---
title: Shorten the setup that every CI job runs before its own work
status: todo
type: task
discovered_from: mara-c9qhw0
created_at: 2026-12-25T17:29:03Z
---

## Goal

A full CI run in less than half of the 295 s it took on 2026-12-25 before the CI changes, so below 147 s. Implements ADR-CI-CHECKS.

## Context

With 14 jobs (mara-c9qhw0) a full run takes 154 s (145 to 198), the median of five reruns of run 51817385871. No single job bounds it any more. On x64 the medians are Hosts 119 and 125 s, Native 123, 98, 103 and 121 s and Release 116 s. The longest job of a run took 137 s (median), the jobs start 6 to 10 s after the request, and the required check adds 9 s after the last job.

So another job of one kind shortens a run by little. What every job shares is the setup before its own work. One Hosts job on x64 (run 51817385871, attempt 4) spent 38 s there:

| Step | Seconds |
| --- | --- |
| Checkout | 2.3 |
| Restore the Rust toolchain | 4.9 |
| `pnpm/action-setup` | 5.7 |
| `actions/setup-node` | 2.3 |
| cargo-nextest and cargo-hakari | about 1 |
| `pnpm install --frozen-lockfile` | 3.8 |
| Restore Cargo's build directories | 5.7 |
| Restore Soufflé and its WebAssembly module | 3.2 |
| Host prerequisites, with Chromium | 7.5 |

A Native job skips the last row. After the setup it builds its tests for 14 to 28 s before the first one runs.

Not tried:

- One cache entry for pnpm, Node and `node_modules` in place of three steps.
- A container image with the toolchains, built when their pins change. A job on a GitHub runner pulls the image on every start, so measure the pull before building anything.
- Splitting Release on x64, 116 s, into lint with the WebAssembly checks and the optimized tests.

Larger runners are ruled out by mara-4kq60p.

## Tasks

- [ ] Measure each idea on one job before changing all of them, with five reruns per side
- [ ] Keep `.github/actions/setup` usable by the release workflow, which restores no cache
