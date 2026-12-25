---
title: Restore the pinned Rust toolchain from a cache in CI instead of downloading it on every job
status: in-progress
type: task
created_at: 2026-12-25T13:30:38Z
---

## Goal

Cut the wall time of CI at least 2x. This issue removes a fixed cost that every job with a toolchain pays, in every scope.

## Context

`rustup toolchain install` downloads and unpacks the six components that `rust-toolchain.toml` pins. In run 51789180664 it took 8.4 s of the 23 s that the native job spent before its first check. The runner image holds another version, so the download repeats on every job.

The release shares the setup action and restores no cache, so the restore belongs in `checks.yml`.

## Tasks

- [ ] Restore the pinned toolchain before setup and save it from one job of each architecture
- [ ] Keep the release workflow free of the cache
- [ ] Measure the setup step on at least five jobs per side
