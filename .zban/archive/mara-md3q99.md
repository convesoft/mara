---
title: Copy compiled dependencies into a new worktree
status: done
type: task
created_at: 2026-12-25T12:04:48Z
closed_at: 2026-12-25T12:09:21Z
---

Goal: the first build in a new worktree compiles only the workspace crates, so that an agent does not wait for third-party crates that another worktree has already built.

Context: asked for by the maintainer on 2026-12-25 in an audit of slow tool calls. Every worktree has its own `target/`, so its first build compiles about 190 crates. Implements ADR-COPY-DEPENDENCY-BUILDS.

- [x] A script that copies the dependencies of a worktree with the same lockfile, manifest and toolchain, run by the worktree setup in `t3.json`
- [x] Tests: the fullest build wins, other dependencies are refused, an own build is kept, a build in progress is skipped

## Summary of Changes

`scripts/copy-dependency-builds.sh` copies the debug builds of the third-party crates from another worktree. The worktree setup in `t3.json` runs it last. ADR-COPY-DEPENDENCY-BUILDS records the design, and `packages/mara-npm/tests/dependency-builds.test.ts` verifies it.

- `cargo nextest run --workspace --no-run` in a new worktree, 2 alternating runs per side with 12 jobs on a busy machine: 34.0 and 37.1 s cold, 20.0 and 25.2 s with the copy included. Cargo compiled 196 crates cold and only the 6 of the workspace after the copy. Compiling those 6 is what remains.
- With optimized dependencies (the change of mara-ckfy81), one run each at different load: 96 s cold, 17.7 s after the copy.
- The copy itself took 3.7 s and 2.5 s from the main checkout, which is on another file system.

Proof: `pnpm run checks:fast`, exit 0.

Ruled out: a target directory that all worktrees share, whose lock would make agents wait for each other, and a per-user cache, which needs saving and pruning.

After the first review: a source needs Cargo's build lock, since a newly seeded worktree has none and a build could start there unseen. Compiled libraries are counted instead of packages, so that a worktree with only `cargo check` loses. A failed copy no longer fails the setup. Each has a test that fails on the first version. The time after the copy was measured on that first version.

## Changed after the maintainer's question

The main checkout is now the only source, and `scripts/refresh-coverage-baseline.sh` keeps it warm. This replaces the choice among worktrees and its comparison of lockfiles, described above.

- The refresh builds the tests for the whole workspace and for `mara` alone. From an empty target directory the first compiled 182 third-party crates and the second 43. After both, `nx run mara:test --test init` and `nx run mara:build` compiled none.
- New tests cover a lock held by Cargo, a missing lock, a failed copy and the builds of the refresh.

Proof: `pnpm run checks:fast`, exit 0, on `main` at 75c393dc merged into this branch.

After the second review: a missing build in the main checkout only builds and never starts a collection, which could lose a current baseline when the tests do not compile. An unreadable lock no longer fails the setup. A test covers each.

After the third review: a failed copy cleans up read-only directories and never fails the setup, which a test covers. The tests that remove permissions say that they cannot run as root, as the Rust tests of that kind do.
