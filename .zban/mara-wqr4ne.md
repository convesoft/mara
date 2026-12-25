---
title: Strengthen six in-process tests that pass when the behavior they name is broken
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:48:34Z
---

## Goal

Six tests of the `mara-in-process` crate pass today even when the behavior they name is broken. After this change each of them fails when it breaks. Only test files change.

## Context

The audit of the repository listed them as `small-crates-01/f4`, `f5` and `f6` and `small-crates-02/f4`, `f8` and `f12`. The tests are in `crates/mara-in-process/tests/library/{inputs,project,write}.rs` and `crates/mara-in-process/tests/write_pauses.rs`.

They cover REQ-WORK-FOLLOWS-CHANGE, REQ-ONE-PROJECT-PER-OPERATION, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-INTERRUPTED-EDIT-LOSES-NOTHING and REQ-WRITERS-SERIALIZED. No contract changes.

## Tasks

- [ ] Strengthen the assertions the six findings name.
- [ ] Break the product code for each one, and see the old test pass and the new one fail.
- [ ] Run each strengthened test ten times in a row.
