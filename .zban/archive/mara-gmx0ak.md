---
title: Share the isolated mara command in four test suites
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:42:48Z
closed_at: 2026-12-25T20:49:03Z
---

## Goal

The `authoring`, `convert`, `fix` and `init` suites of `mara` start their `mara` child from one support file, and every child runs with the arguments, working directory, environment and streams it had before.

Mara items: ADR-TEST-SUPPORT-MODULES. It does not change.

## Context

Audit unit `cross:X02`, findings `clones-02/f3`, `clones-02/f4` and `clones-03/f2`. Each suite built the same command: an empty environment, `LLVM_PROFILE_FILE` when set, `MARA_NO_DAEMON=1` and a null stdin.

The copies differ in two points.

- Arguments. `authoring` adds `--debug-stats --format json`, `convert` adds `--format json`, `fix` adds `--format` with a chosen format, and `init` adds nothing. Each suite keeps its own arguments.
- Streams. `authoring` set neither stdout nor stderr in its builder. Each of its callers either piped both or called `output()`, which pipes them. The shared builder pipes both.

Reported audit bugs in the edited files keep their behavior, such as `mara-tests-18/n1.1` in `fix.rs`.

## Tasks

- [x] `support/command.rs` builds the command, and the four suites use it
- [x] The arguments, working directory, environment and streams of every child equal those of the base
- [x] Without the daemon isolation, a named test fails in each suite, or the suite is reported

## Summary of Changes

All three findings are merged into `mara(directory)` in `crates/mara/tests/support/command.rs`. It returns an unstarted `Command`, so callers still add arguments, pause points and the file size limit. No Mara item changes and no `@mara` marker moves.

Proof, on Linux arm64 against the base `2d437623`:

- A temporary log in `main.rs` recorded for each `mara` child its test, arguments, working directory, complete environment, the kind and open flags of its three streams, its signal masks and its file size and core limits. After replacing the random suffix of temporary directories, the sorted logs of the old and the new code are byte-identical. They hold 672 children from 90 tests: `authoring` 259, `convert` 211, `fix` 141, `init` 61. A second run with `LLVM_PROFILE_FILE` set gives identical logs too.
- Without `MARA_NO_DAEMON`, in a sandbox with its own runtime directory, 7 of the 90 tests fail. With it, the `authoring` and `fix` suites pass in the same sandbox.
  - `authoring`: `pauses::refuses_an_edit_whose_file_changed_at_either_pause` and `pauses::after_a_changed_file_stop_that_replaced_files_fix_validate_and_the_mid_recover`
  - `fix`: `an_interrupted_fix_leaves_each_file_old_or_new_and_reports_what_is_left`, `fixes_what_a_rename_stopped_after_its_id_row_leaves`, `refuses_when_a_file_changes_at_the_pause_before_step_2`, `refuses_when_the_first_file_changes_at_its_pause_before_its_rename` and `the_file_size_limit_kills_a_fix_that_inherits_an_ignored_signal`
  - `convert` and `init`: none. No test there notices lost daemon isolation. The children are the same as before, so this gap is older than the change.
- `pnpm run checks:fast` passes with the counts of the base: 1,068 nextest tests, 781 of them in `mara`, and 248 npm tests.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,268 tests in source before and after.

Ruled out: extending `support/run.rs`, because it holds a finished `--debug-stats` run and builds no command. `convert`, `fix` and `init` do not include it. Also ruled out: a format parameter in the shared builder, because each suite passes different leading arguments. The findings ask for an entry in `integration-scope.sh`, which is obsolete since CI derives the suites from the includes.
