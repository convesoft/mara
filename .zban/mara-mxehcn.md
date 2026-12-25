---
title: Remove comment noise, a no-op wrapper and wordy idioms from the code tests
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:54:36Z
---

## Goal

The test code in `crates/mara/tests/code` carries no comment that repeats or contradicts the code, no wrapper that does nothing and no needless copy, and every test proves what it proved before.

## Context

A full audit of the repository listed 14 mechanical findings in this suite. Two of them (needless clones in `add.rs` and `edits.rs`) belong to the change that turns on `clippy::redundant_clone`. The tests cover [REQ-CODE-MARKER-LINKS](../docs/code.mara.md) and related requirements. No Mara item, marker, assertion or expected value changes.

Reported bugs in the same files stay as they are, because fixing them is other work: loose or missing checks at `add.rs:29,302,686`, `apex.rs:117,167`, `edits.rs:283,420`, `facts.rs:496,534`, `languages.rs:415`, `markers.rs:231,309` and `update.rs:56,70,119` (lines of commit 11355cbd).

## Tasks

- [ ] Delete comments that repeat the code: `add.rs`, `catalog.rs`, `facts.rs`, `markers.rs`
- [ ] Correct comments that contradict the code: `main.rs`, `markers.rs`, `postgres.rs`, `update.rs`
- [ ] Inline the one-caller `project` helper of `apex.rs`
- [ ] Borrow or move instead of copying: `catalog.rs`, `languages.rs`, `postgres.rs`
- [ ] Prove that no test, marker or verification link was lost
