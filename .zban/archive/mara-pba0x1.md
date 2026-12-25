---
title: Refresh every machine's main checkout with one dependency build
status: done
type: task
related:
  - mara-md3q99
  - mara-nmckpr
created_at: 2026-12-25T13:19:26Z
closed_at: 2026-12-25T13:23:48Z
---

Goal: the main checkout of every machine keeps builds and a coverage baseline for new worktrees, without building the same crates twice.

Context: agreed with the maintainer on 2026-12-25. Only the agent that merges runs `scripts/refresh-coverage-baseline.sh`, on its own machine, so two other machines had neither. Since ADR-HAKARI-FEATURES, the script's second build, of `mara` alone, compiles nothing after the build of the workspace. Changes ADR-COPY-DEPENDENCY-BUILDS.

- [x] Build the tests once in the refresh
- [x] Tell agents to start the refresh when they begin an issue

## Summary of Changes

- `scripts/refresh-coverage-baseline.sh` builds the tests once, for the workspace. In a refresh of the real main checkout at 11355cbd, the second build compiled no crate.
- `AGENTS.md` and `docs/distribution.mara.md` tell an agent to start the refresh when it begins an issue. When the main checkout is current, it only pulls `main`.
- Refreshes of one checkout run one after the other, and each records the commit at which it started. The first review found that a pull during a collection could mark an outdated baseline as current.
- Proof: `pnpm run checks:fast` exits 0. The two tests of a moving `main` and of two refreshes at once fail on the script of 5ca19117, the test of a kill during the collection fails on that of b2c8cf69, the test of a process that the pull leaves behind fails on that of 3453d8da, and the test of a kill during the pull fails on that of b9cd70d6.
- Ruled out: releasing the lock for the pull. After a kill, a second pull beside the first left changes in the checkout, and later refreshes then skipped it.
- Ruled out: running the script under `flock --close`. A kill then releases the lock while the collection goes on, and `flock` does not find a script named without a directory.
- Ruled out: refreshing other machines from the one that merges, because an agent cannot assume access to them.
