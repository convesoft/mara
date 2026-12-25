---
title: Remove comment noise, dead code and wordy idioms from the engine's authoring, code, document, rules and program modules
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:01:21Z
closed_at: 2026-12-25T16:18:19Z
---

The slop audit at `11355cbd` found comments that repeat or contradict the code, dead code, wrappers that do nothing and wordy idioms in `crates/mara-engine/src`. This issue covers `authoring`, `code`, `config`, `diagnostic`, `document`, `evaluation`, `facts`, `fix`, `pattern` and `program`. A second issue covers the other modules. The engine behaves exactly as before.

- [x] Apply the mechanical findings of these modules
- [x] Show that no test, check or marker is lost

Out of scope: guards that the audit calls impossible cases, clones that `clippy::redundant_clone` will find, and the reported bugs in these files, whose behavior stays as it is.

## Summary of Changes

- Applied the audit's mechanical findings in these modules: stale and redundant comments, unread syntax nodes and derives, one-caller wrappers, and copies made only to be read once.
- `pnpm run checks:fast`, `mara-engine:build:wasm32`, `mara-wasm:lint:wasm32` and `mara:test:performance` pass, which together are `pnpm run checks`. 1,066 nextest and 216 Vitest cases ran before and after.
- `verification-changes` and `test-changes` against `003f3f8a` return only their `complete` row. No marker was lost or moved.

Ruled out:

- `engine-src-06/f6`, moving the MID out of `head.anchor` in `read_item`, compiles only after a guard is removed, so it belongs to the guard pass.
- `engine-src-01/f9` is left to `clippy::redundant_clone`.
- The reported bugs in these files keep their behavior: `config.rs:157` and `config.rs:167`, `fix.rs:227`, `fix.rs:453` and `fix.rs:658`, `code.rs:353`, `program.rs:234` and `evaluation/explain.rs:402`, `:873` and `:1032`.
