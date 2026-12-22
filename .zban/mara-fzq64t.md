---
title: Reuse Soufflé builds across worktrees through a per-user cache
status: in-progress
type: task
created_at: 2026-12-22T17:53:19Z
---

Goal: a new Mara worktree gets the native and WebAssembly Soufflé without rebuilding them, and never reuses a build made from different scripts or patches.

Each worktree builds its own copy into `target/`. A build needs Flex 2.6.4 and, for WebAssembly, the pinned Emscripten SDK, which most machines lack, although the scripts and patches rarely change.

- [ ] The Nx targets `souffle` and `souffle-wasm` copy a build of the same script and patches from a per-user cache when `target/` has none, with neither Flex 2.6.4 nor `emcc` on `PATH`
- [ ] A changed script or patch misses the cache, and a damaged entry is refused
- [ ] The build scripts stay byte-identical, so that existing builds and the CI cache keys remain valid
- [ ] Messages that tell a checkout how to get Soufflé name a command that uses the cache
- [ ] The decision is recorded in `docs/distribution.mara.md` as ADR-SOUFFLE-USER-CACHE
- [ ] A fresh worktree gets both real builds from the seeded cache

Out of scope: `CARGO_TARGET_DIR` (mara-6z7bjs) and the T3 worktree creation script, which follows the merge.
