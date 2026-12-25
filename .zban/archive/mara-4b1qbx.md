---
title: Turn on clippy::redundant_clone for the workspace
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:47:10Z
closed_at: 2026-12-25T19:16:47Z
---

A clone of a value that is never used again cannot enter the Rust code, because the `lint` target fails on it.

A full audit found clones left at the last use of a value. `clippy::redundant_clone` finds them, but it is in Clippy's `nursery` group and is off by default. No crate inherits workspace lints today.

Implements ADR-REDUNDANT-CLONE-LINT.

- [x] Record the decision.
- [x] Turn the lint on for every crate with code, and lint the `wasm32` build as well.
- [x] Remove the reported clones and change nothing else.
- [x] Prove that `lint` fails on a new redundant clone.

## Summary of Changes

- `redundant_clone` is `warn` in `[workspace.lints.clippy]`. Five crates inherit it. `mara-wasm` repeats it beside its own `[lints.cargo]` table. `workspace-hack` has no code and stays without it. The `lint` target fails on the warning.
- The 38 clones that the lint reports are gone. Nothing else in the Rust code changes, except formatting and a closure in `tests/authoring/writes.rs` that now takes its two values directly.

Proof, after the merge of `main` at e8b46e4f:

- `pnpm run checks:fast`, `pnpm nx run mara-engine:build:wasm32` and `pnpm nx run mara-wasm:lint:wasm32` exit 0. The counts equal those of `main`: 1,066 nextest cases, 1 doctest and 248 Vitest cases.
- With a redundant clone added, `docs-checks:lint` and `mara-wasm:lint:wasm32` exit 1. `docs-checks:lint` also exits 1 without the crate's `[lints]` table.

Ruled out:

- An `@mara enforces` marker. It does not count in `Cargo.toml`, so the decision has no `Enforcement`.
- `lints.workspace = true` in `mara-wasm`. Cargo refuses it beside the crate's own lint level.
- The other Clippy lints for needless clones and conversions. A prototype judged most of their reports to be noise.

The lint does not see a clone where a borrow would do. Seven audit findings keep such a part: engine-src-21/f2, engine-src-27/f5, mara-src-04/f16, mara-src-12/f7, mara-tests-02/f9, mara-tests-03/f5 and mara-tests-05/f5.
