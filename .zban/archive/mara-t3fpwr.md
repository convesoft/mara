---
title: Restore the pinned Rust toolchain from a cache in CI instead of downloading it on every job
status: done
type: task
created_at: 2026-12-25T13:30:38Z
closed_at: 2026-12-25T15:35:11Z
---

## Goal

Cut the wall time of CI at least 2x. This issue removes a fixed cost that every job with a toolchain pays, in every scope.

## Context

`rustup toolchain install` downloads and unpacks the six components that `rust-toolchain.toml` pins. In run 51789180664 it took 8.4 s of the 23 s that the native job spent before its first check. The runner image holds another version, so the download repeats on every job.

The release shares the setup action and restores no cache, so the restore belongs in `checks.yml`.

## Tasks

- [x] Restore the pinned toolchain before setup and save it from one job of each architecture
- [x] Keep the release workflow free of the cache
- [x] Measure the setup step on at least five jobs per side

## Summary of Changes

Each job that sets up the toolchains restores the pinned Rust toolchain from a cache entry before setup. The Release job of each architecture saves the entry when it is missing. A restore that did not complete counts as a miss, and the job removes what it left. The release workflow restores no cache.

Measured on five reruns per side, alternated, of run 51792158849 (`main` at `11355cbd`) and run 51795548117 (this change). Median seconds of the setup step, and with the cache of the restore and setup steps together:

| Job | x64 before | x64 after | arm64 before | arm64 after |
| --- | --- | --- | --- | --- |
| Hosts | 21 | 12 | 14 | 14 |
| Native | 21 | 16 | 19 | 13 |
| Release | 22 | 14 | 19 | 10 |

So a job saves 5 to 9 s, except Hosts on arm64, which saves none. The wall time of a full run went from 295 s (232 to 313) to 287 s (254 to 312), which is within the spread of either side. The entries take 230 MB on x64 and 197 MB on arm64 of a repository cache that held 9.94 GB of its 10 GB.

Proof: `pnpm run checks:fast` exits 0 on `8fbd3e7b`. An independent thermo-nuclear review cleared `8fbd3e7b` after its one finding, the partial restore, was fixed.

Ruled out:

- The restore in the shared setup action. The release workflow uses that action and restores no cache.
- Saving from every job. One job of each architecture is enough, and a second save of the same key fails.
