---
title: Remove repeated comments, dead code and wordy idioms from six small areas
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:59:29Z
closed_at: 2026-12-25T16:18:28Z
---

A full audit found code in six small areas that a reader has to work through for nothing: comments that repeat the code or cite an unnamed review, a return value nobody uses, helpers with one caller, needless copies, and three stale comments. This issue removes it. Behavior and test assertions stay as they are.

The areas are `crates/docs-checks/Cargo.toml`, `packages/mara-browser`, `crates/mara-engine/tests/programs.rs`, `crates/mara-in-process/tests`, `crates/mara-node/src/lib.rs` and `crates/mara-wasm/src/lib.rs`.

Two of the 22 findings stay out:

- `npm-01/f2` removes a guard for a state that cannot happen in `packages/mara-browser/daemon.js`. Guards have their own pass.
- `small-crates-03/f1` removes a clone in `crates/mara-node/src/lib.rs`. The change that turns on `clippy::redundant_clone` fixes it.

The edited code implements REQ-NODE-LIBRARY and REQ-BROWSER-LOCAL-WORKSPACE. Neither contract changes.

The audit also reported bugs in the edited files. They keep their behavior here, among them the quiet default for a malformed `boundary` in `programs.rs` (`engine-tests-01/b1`) and the dropped null arguments in `daemon.js` (`npm-01/b1`).

- [x] Apply the 20 remaining findings
- [x] Show that no test, marker or check is lost, and that the `wasm32` checks pass

## Summary of Changes

The 20 findings are applied in 12 files, which removes 31 lines net. The Node addon now writes the stats object into its answer as `debug_stats::line` prints it, instead of parsing and printing it again. The `wasm32` module moves a call's arguments out of the header instead of cloning them. The rest is comments, test helpers and one unused `export`.

Proof, against the base `003f3f8a`:

- `pnpm run checks:fast` passes. The same 1,066 nextest cases and 214 Vitest cases ran and passed before and after.
- `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.
- `verification-changes` and `test-changes` return only their `complete` rows, with 1,252 tests in the source on both sides. No `@mara` marker was lost or moved.

Ruled out: reporting a malformed `boundary` in `programs.rs`. It would change what the test accepts, so the quiet default stays.
