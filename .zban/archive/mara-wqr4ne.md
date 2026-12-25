---
title: Strengthen six in-process tests that pass when the behavior they name is broken
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:48:34Z
closed_at: 2026-12-25T18:58:55Z
---

## Goal

Six tests of the `mara-in-process` crate pass today even when the behavior they name is broken. After this change each of them fails when it breaks. Only test files change.

## Context

The audit of the repository listed them as `small-crates-01/f4`, `f5` and `f6` and `small-crates-02/f4`, `f8` and `f12`. The tests are in `crates/mara-in-process/tests/library/{inputs,project,write}.rs` and `crates/mara-in-process/tests/write_pauses.rs`.

They cover REQ-WORK-FOLLOWS-CHANGE, REQ-ONE-PROJECT-PER-OPERATION, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-INTERRUPTED-EDIT-LOSES-NOTHING and REQ-WRITERS-SERIALIZED. No contract changes.

## Tasks

- [x] Strengthen the assertions the six findings name.
- [x] Break the product code for each one, and see the old test pass and the new one fail.
- [x] Run each strengthened test ten times in a row.

## Summary of Changes

- `small-crates-01/f4`: compare the listed directories, compare the diagnostics of an unchanged project with those of the first request, and check the hash of a schema that is the configuration or a `.gitignore`.
- `small-crates-01/f5`: where permissions do not apply, every document must be an input. Only `EILSEQ` and `EINVAL` excuse a file system that refuses the name that is not UTF-8.
- `small-crates-01/f6`: where permissions do not apply, check the documents, the work and every diagnostic, and go on to the case at the project root.
- `small-crates-02/f4`: where permissions do not apply, selection must reach the outer project.
- `small-crates-02/f8`: a held lock must refuse with `WouldBlock`, and the written item must have its `refines` relation to REQ-AAA.
- `small-crates-02/f12`: read back the other program's contents after a refusal in step 2, and the first file after a failed rename.

The tests that depend on file permissions assert both outcomes. They run as any user. `write_pauses.rs` requires a user other than root, because its failed rename cannot be produced as root.

## Proof

- For each finding the product code was broken in source and restored. The old test passed and the new one failed, with two exceptions. Root was simulated with `unshare -r`.
- `f6`: as root the old test already failed on correct code, at the assertion on the documents. The new one passes there, and fails when the diagnostic of the root `.gitignore` is dropped.
- The lock half of `f8` and the file name half of `f5`: no change to product code causes those errors, so the test input injected one. The old tests passed and the new ones failed.
- Each strengthened test passed 10 of 10 runs as a normal user and, except `write_pauses`, 10 of 10 as simulated root.
- The targets of `pnpm run checks:fast` pass, run as three commands: `fmt-check lint typecheck`, `validate zban-check` and `test` with `NX_RUST_TEST_MODE=full`. 51 `mara-in-process` tests ran before and after.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost.

Two entries of the audit's bug list, `small-crates-02/b2` and `b3`, are the gaps that `f12` closes.
