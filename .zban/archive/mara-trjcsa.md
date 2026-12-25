---
title: Declare the shared Nx settings of the targets once
status: done
type: task
tags:
  - slop-audit
related:
  - mara-6z7bjs
created_at: 2026-12-25T19:45:10Z
closed_at: 2026-12-25T19:53:35Z
---

## Goal

The Nx settings that targets repeat exist once, and every target does what it does today. Unit X17 of the audit cleanup, for ADR-NX-RUST-TASKS.

## Context

- `mara:test` and `mara:validate` list the same 14 inputs: `TMPDIR`, the 12 test hooks and the Soufflé probe (config-01/f3). mara-6z7bjs asks for one shared input.
- `mara-wasm:build` declares an output that nx-rust 1.0.0-rc.8 already infers (config-01/f2).
- `nx.json` repeats the defaults of Nx and its plugins, and names two inputs that no target needs (config-01/f4).
- The two Vitest `tsconfig.json` files repeat nine options (config-01/f6, node-host-tests-05/f1). A shared root file would change which files invalidate a cache. That is out of scope here.

## Tasks

- [x] One named input for both targets
- [x] Remove the repeated output and the repeated defaults
- [x] Compare what Nx resolves for every target before and after
- [x] Pass the local checks

## Summary of Changes

- `nx.json` declares the input `maraRuntime`: `TMPDIR`, the 12 test hooks and the Soufflé probe. `mara:test` and `mara:validate` name it in place of their equal lists. This completes one task of mara-6z7bjs.
- `mara-wasm:build` no longer declares `mara_wasm.wasm`. nx-rust infers the same path from the build options.
- `nx.json` no longer holds the empty `sharedGlobals`, the unused `production`, the built-in `default`, or plugin options that equal the defaults. All three plugins stay registered, and `build` of the TypeScript plugin stays on.

Proof:

- `nx show project --json` of all 10 projects differs only in the three places above. Expanded by Nx's `HashPlanInspector`, the files, variables, commands, dependency outputs and packages that each of the 102 targets and configurations hashes are equal.
- The resolved output paths of `mara-wasm:build` are equal, with and without `all-features`.
- `cargo metadata` of `mara` and `mara-wasm` differs only in these Nx tables.
- `pnpm run checks:fast` passes with 779 and 287 nextest cases and 248 Vitest cases, the same as at the base, 2d7f342d.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,266 tests on both sides. No marker was lost or moved.

Ruled out:

- A shared `tsconfig.vitest.json` for the two Vitest projects (config-01/f6, node-host-tests-05/f1). The host tests' file is an input of `mara:test`, `mara:validate` and other targets of `mara`. Options moved to a root file would stop invalidating them, and both type checks would gain an input. The unit allows no change in what invalidates a cache.

Items: ADR-NX-RUST-TASKS, unchanged.
