---
title: Remove comment noise, wrappers and wordy idioms from the engine's read, relink, snapshot, validation and write modules
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:18:19Z
closed_at: 2026-12-25T16:23:33Z
---

The slop audit at `11355cbd` found comments that repeat or contradict the code, wrappers that do nothing and wordy idioms in `crates/mara-engine/src`. This issue covers `read`, `relink`, `scan`, `schema`, `snapshot`, `validation`, `work` and `write`, with the signature of `Object::array` in `json.rs` that two findings need. mara-6wnjd1 covers the other modules. The engine behaves exactly as before.

- [x] Apply the mechanical findings of these modules
- [x] Show that no test, check or marker is lost

Out of scope: guards that the audit calls impossible cases, clones that `clippy::redundant_clone` will find, and the reported bugs in these files, whose behavior stays as it is.

## Summary of Changes

- Applied the audit's mechanical findings in these modules: stale and redundant comments, one-caller wrappers, and copies made only to be read once. `Object::array` in `json.rs` now also takes owned strings, which two findings need.
- `pnpm run checks:fast`, `mara-engine:build:wasm32`, `mara-wasm:lint:wasm32` and `mara:test:performance` pass, which together are `pnpm run checks`. 1,066 nextest and 216 Vitest cases ran before and after.
- `verification-changes` and `test-changes` against `003f3f8a` return only their `complete` row. No marker was lost or moved.

Ruled out:

- `engine-src-16/f9`, an `ExactSizeIterator` bound on `result_key`, conflicts with `engine-src-17/f11` and `engine-src-18/f2`. They pass chained iterators, which have no exact size in Rust's types.
- `engine-src-19/f3`, `engine-src-21/f2` and `engine-src-27/f5` are left to `clippy::redundant_clone`.
- The reported bugs in these files keep their behavior, among them `write.rs:527`, `write/read_back.rs:977`, `read/search.rs:475`, `snapshot.rs:394` and `validation/checks.rs:385`.
