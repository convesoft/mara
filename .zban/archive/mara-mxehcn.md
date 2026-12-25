---
title: Remove comment noise, a no-op wrapper and wordy idioms from the code tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:54:36Z
closed_at: 2026-12-25T16:04:56Z
---

## Goal

The test code in `crates/mara/tests/code` carries no comment that repeats or contradicts the code, no wrapper that does nothing and no needless copy, and every test proves what it proved before.

## Context

A full audit of the repository listed 14 mechanical findings in this suite. Two of them (needless clones in `add.rs` and `edits.rs`) belong to the change that turns on `clippy::redundant_clone`. The tests cover REQ-CODE-MARKER-LINKS in `docs/code.mara.md` and related requirements. No Mara item, marker, assertion or expected value changes.

Reported bugs in the same files stay as they are, because fixing them is other work: loose or missing checks at `add.rs:29,302,686`, `apex.rs:117,167`, `edits.rs:283,420`, `facts.rs:496,534`, `languages.rs:415`, `markers.rs:231,309` and `update.rs:56,70,119` (lines of commit 11355cbd).

## Tasks

- [x] Delete comments that repeat the code: `add.rs`, `catalog.rs`, `facts.rs`, `markers.rs`
- [x] Correct comments that contradict the code: `main.rs`, `markers.rs`, `postgres.rs`, `update.rs`
- [x] Inline the one-caller `project` helper of `apex.rs`
- [x] Borrow or move instead of copying: `catalog.rs`, `languages.rs`, `postgres.rs`
- [x] Prove that no test, marker or verification link was lost

## Summary of Changes

Applied 12 of the 14 findings in 9 files. `edits.rs` is unchanged, because its one finding belongs to the `clippy::redundant_clone` change.

Proof, against base 003f3f8a:

- `pnpm run checks:fast` exits 0. The `mara` suite ran 779 tests before and after, all passed.
- `verification-changes` and `test-changes` each return only their `complete` row, with 1,252 tests in source on both sides.
- The marker comparison reports 0 lost and 0 moved.

Ruled out: a closure that returns the borrowed text in `catalog.rs` and `languages.rs`. The compiler cannot infer its lifetime, so both are local functions.
