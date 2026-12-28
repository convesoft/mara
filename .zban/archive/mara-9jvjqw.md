---
title: Check for emcc in dev doctor
status: done
type: task
created_at: 2026-12-28T12:28:09Z
closed_at: 2026-12-28T12:48:43Z
---

On a machine without the Emscripten SDK, `dev setup` fails at `souffle/cached.sh wasm` when the per-user cache has no matching build, after it has built the native Soufflé. `dev doctor` does not name the missing tool, because `programs` in `[doctor]` of `dev.toml` leaves it out.

Implements ADR-DEV-COMMANDS, which declares `doctor` in the root `dev.toml`.

- [x] `dev doctor` looks for `emcc` and names it when it is missing

`dev doctor` then also fails on a machine that has a cached WebAssembly build and no SDK. The maintainer asked for this check on 2026-12-28. `dev doctor` checks only that the program exists. `souffle/build-wasm.sh` still checks its version.

## Summary of Changes

- `programs` in `[doctor]` of the root `dev.toml` names `emcc`. "Build Soufflé" in `docs/distribution.mara.md` says that `dev doctor` fails without it, even if a cached build lets `dev setup` succeed.
- Proof: `dev doctor`, run as a systemd user service with `node_modules/.bin` on `PATH`, exits 0 with `emcc`. With a `PATH` that lacks only `emcc`, it prints `dev: cannot find the program emcc` and exits 1.
- Proof: `dev checks` exits 0.
- A plain `dev doctor` in an agent shell on t3gion exits 1 with and without this change. `dev-npm` is only in `node_modules/.bin`, and `memory_high` in `~/.config/dev/config.toml` exceeds the limit of the agent's control group.
- Ruled out: a sentence in AGENTS.md. It already links to "Build Soufflé" and does not mention `dev doctor`.
