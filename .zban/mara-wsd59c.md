---
title: Remove repeated comments, dead code and wordy idioms from six small areas
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:59:29Z
---

A full audit found code in six small areas that a reader has to work through for nothing: comments that repeat the code or cite an unnamed review, a return value nobody uses, helpers with one caller, needless copies, and three stale comments. This issue removes it. Behavior and test assertions stay as they are.

The areas are `crates/docs-checks/Cargo.toml`, `packages/mara-browser`, `crates/mara-engine/tests/programs.rs`, `crates/mara-in-process/tests`, `crates/mara-node/src/lib.rs` and `crates/mara-wasm/src/lib.rs`.

Two of the 22 findings stay out:

- `npm-01/f2` removes a guard for a state that cannot happen in `packages/mara-browser/daemon.js`. Guards have their own pass.
- `small-crates-03/f1` removes a clone in `crates/mara-node/src/lib.rs`. The change that turns on `clippy::redundant_clone` fixes it.

The edited code implements REQ-NODE-LIBRARY and REQ-BROWSER-LOCAL-WORKSPACE. Neither contract changes.

The audit also reported bugs in the edited files. They keep their behavior here, among them the quiet default for a malformed `boundary` in `programs.rs` (`engine-tests-01/b1`) and the dropped null arguments in `daemon.js` (`npm-01/b1`).

- [ ] Apply the 20 remaining findings
- [ ] Show that no test, marker or check is lost, and that the `wasm32` checks pass
