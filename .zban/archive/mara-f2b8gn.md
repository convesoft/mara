---
title: Share the file size limit that stops a write in four test suites
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:04:57Z
closed_at: 2026-12-25T20:28:30Z
---

## Goal

The `code`, `convert`, `fix` and `relink` suites of `mara` take the file size limit that stops a write from one support file, and they stop each write where they stopped it before.

Mara items: ADR-TEST-SUPPORT-MODULES, REQ-INTERRUPTED-EDIT-LOSES-NOTHING. Neither changes.

## Context

Audit unit `cross:X03`, findings `clones-02/f1`, `mara-tests-05/f4`, `mara-tests-10/f10`, `mara-tests-18/f11` and `mara-tests-33/f1`. Each suite had its own `pre_exec` closure that sets `RLIMIT_FSIZE`, a soft core limit of 1 byte and the action of `SIGXFSZ`.

The copies differ in one point. `code` and `relink` set `SIGXFSZ` to its default action when the write should be killed. `convert` and `fix` inherit the action, so their killed cases fail when the test process ignores the signal (audit bugs `mara-tests-10/b3` and `mara-tests-18/b2`). The shared helper sets the default action.

## Tasks

- [x] `support/file_limit.rs` holds the limit, and the four suites use it
- [x] Each test stops at the same files, at the same limits and with the same result as before
- [x] A test covers a killed write whose process inherits an ignored `SIGXFSZ`
- [x] Without the limit, a named test fails in each suite

## Summary of Changes

All five findings are merged into `limit_file_size` in `crates/mara/tests/support/file_limit.rs`. The size and the choice between a killed and a failed write stay parameters. The limit is set in the child between `fork` and `exec`, as before, so neither the test process nor another child gets it. No Mara item changes and no `@mara` marker moves.

Proof, on Linux against the base `679f1268`:

- A temporary log recorded each limited write: the test, the limit, the exit status or signal, and the size and hash of every file it left. The sorted logs of the old and the new code are byte-identical, with 30 stops.
  - `fix`, `an_interrupted_fix_leaves_each_file_old_or_new_and_reports_what_is_left`: 6
  - `code`, `stops_a_rename_at_each_code_file`: 4
  - `relink`, `stops_a_move_at_each_file_in_each_way`: 6
  - `relink`, `stops_a_rename_at_each_file_in_each_way`: 6
  - `convert`, `stopped_by_the_file_size_limit_at_each_file_then_rerun`: 8
- With a helper that sets no limit, all five tests and the new one fail.
- With a helper that inherits the action of `SIGXFSZ`, as `convert` and `fix` did, only the new test `the_file_size_limit_kills_a_fix_that_inherits_an_ignored_signal` fails.
- `pnpm run checks:fast` passes. `mara` runs 780 tests, the 779 of the base and the new one.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,266 tests in source before and 1,267 after.

Ruled out: a parameter that keeps the inherited signal action. No test needs it, and it makes the killed cases depend on the launcher. The limit in `daemon/main.rs` stays, because no finding covers it, it sets no core limit and it is a setup function that its suite passes on.
