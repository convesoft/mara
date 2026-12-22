---
title: Reuse Soufflé builds across worktrees through a per-user cache
status: done
type: task
created_at: 2026-12-22T17:53:19Z
closed_at: 2026-12-22T18:01:22Z
---

Goal: a new Mara worktree gets the native and WebAssembly Soufflé without rebuilding them, and never reuses a build made from different scripts or patches.

Each worktree builds its own copy into `target/`. A build needs Flex 2.6.4 and, for WebAssembly, the pinned Emscripten SDK, which most machines lack, although the scripts and patches rarely change.

- [x] The Nx targets `souffle` and `souffle-wasm` copy a build of the same script and patches from a per-user cache when `target/` has none, with neither Flex 2.6.4 nor `emcc` on `PATH`
- [x] A changed script or patch misses the cache, and a damaged entry is refused
- [x] The build scripts stay byte-identical, so that existing builds and the CI cache keys remain valid
- [x] Messages that tell a checkout how to get Soufflé name a command that uses the cache
- [x] The decision is recorded in `docs/distribution.mara.md` as ADR-SOUFFLE-USER-CACHE
- [x] A fresh worktree gets both real builds from the seeded cache

Out of scope: `CARGO_TARGET_DIR` (mara-6z7bjs) and the T3 worktree creation script, which follows the merge.

## Summary of Changes

`scripts/cached-souffle.sh native|wasm` runs in front of the two unchanged build scripts, and the Nx targets `souffle` and `souffle-wasm` call it. It copies a matching entry from `${XDG_CACHE_HOME:-~/.cache}/mara-build/souffle/`, lets the build script check the copy, and saves a build that passed.

Checks:

- The full `pnpm run checks` passed, including 45 release performance tests.
- A fresh clone with Flex 2.7.9 and no `emcc` on `PATH` got both builds through Nx, byte-identical to the seed.
- In that clone, a changed `souffle-records.patch` missed the cache for both builds. Entries with a changed licence, in a disposable copy of the cache, were refused.
- A native build from source with Flex 2.6.4 took 1m43s, was saved with its licence, and a second clone reused it.
- 16 tests in `packages/mara-npm/tests/souffle-cache.test.mjs` cover both builds with stand-in build scripts, including four worktrees that build at once.

No WebAssembly build from source was run. That path is tested with a stand-in.

## Decisions made

- ADR-SOUFFLE-USER-CACHE: the cache is a script of its own. Editing the build scripts would change their checksum, which would invalidate every existing build and CI's cache keys. A build script run directly bypasses the cache.
- The error for a missing Soufflé in a checkout names `scripts/cached-souffle.sh native` instead of `scripts/build-souffle.sh`.
