---
title: Share the pause loop, the checked run and the tree comparison of code, relink and init
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:52:44Z
closed_at: 2026-12-25T21:23:25Z
---

Outcome: the suites `code`, `relink` and `init` of `mara` take their pause loop, and `code` and `relink` their check of an exit status and their comparison of a project tree, from `crates/mara/tests/support/`. Each test pauses, releases and compares as before.

Unit `X04` of the cross-area merges in the slop audit. Findings: clones-01/f12, clones-02/f6, clones-03/f4, mara-tests-08/f2, mara-tests-08/f5, mara-tests-08/f6, mara-tests-19/f12, mara-tests-33/f7, mara-tests-33/f8.

Mara item: ADR-TEST-SUPPORT-MODULES (unchanged). CI derives the suites from the includes, so no CI script changes.

- [x] Log the pauses, exit status and streams of each test before the first edit
- [x] `support/pauses.rs` holds the pause loop of the three suites
- [x] `support/tree.rs` holds `Tree`, `unchanged` and the checked run of `code` and `relink`, which keep their own tree walks
- [x] The log after the last edit equals the first
- [x] A broken loop and a broken comparison each fail a named test, or the gap is recorded

## Summary of Changes

All nine findings are merged. `support/pauses.rs` holds `paused(command, at)`, used by `code`, `relink` and `init`. `support/tree.rs` holds `Tree`, `unchanged` and `run_status`, used by `code` and `relink`. No Mara item changes and no `@mara` marker moves.

How the copies differed:

- All three loops polled every 2 ms, gave up after 60 seconds, called the callback before they removed `paused`, and collected the output when the child ended without pausing. So the shared loop has no parameter for any of that.
- `code` gave its callback no index. Its callbacks now ignore the index.
- `init` named its temporary directory `mara-init-pause-` and the others `mara-pauses-`. The shared loop uses `mara-pauses-`. The panic messages of `init` for a child that cannot start or be waited for changed their wording to match.
- `init` includes `pauses.rs` under `cfg(debug_assertions)`, as its test was before. `code` and `relink` include it in every build, as their own loops were.
- `code` and `relink` keep their own walks of the file system: `code` reads a link as itself and an unreadable directory as empty.
- `Project::mara` of `relink` loses its `env` parameter, because only the pause loop passed a variable.

Proof, on Linux arm64 against the base `f584cfbe`:

- A temporary log recorded each pause with its index and content, each checked or paused `mara` child with its status and both streams, and each tree comparison with its case and number of files. After replacing ports, process IDs and the random suffix of temporary directories, the logs of the old and the new code are equal for all 120 tests that wrote one. They hold 131 pauses in 7 tests and 854 children. `languages::each_language_of_the_catalog_is_added_owns_markers_and_falls_back` runs its children on several threads, so its 108 records were compared sorted. Two runs of the old code differ in that order too.
- A loop that releases without calling the callback fails 7 tests:
  - `code`: `add::refuses_a_configuration_changed_at_the_pause_before_step_2`, `edits::refuses_a_rename_whose_code_file_changed_before_writing`, `edits::stops_a_rename_at_each_code_file`
  - `relink`: `interrupted::stops_a_move_at_each_file_in_each_way`, `interrupted::stops_a_rename_at_each_file_in_each_way`, `safety::refuses_an_edit_whose_file_changed_before_its_first_write`
  - `init`: `refuses_a_file_created_while_it_waits_and_leaves_nothing_behind`
- A comparison that ignores the bytes fails no test in `code` or `relink`. Every caller expects unchanged files and `mara` leaves them unchanged, so only a faulty `mara` that also keeps the mtime would show it. The gap is older than this change. A comparison that requires different bytes fails 37 tests, such as `code` `add::holds_every_spelling_of_the_pinned_repository_to_its_pin` and `relink` `renaming::renames_an_id_wherever_it_is_a_handle`, so both suites reach the shared code.
- A checked run that expects another status fails 117 of the 123 tests of the two suites.
- Optimized, the three suites compile without a warning under clippy with `-D warnings`. The same 13 of their tests fail before and after, because they need the test hooks of debug builds and carry no gate. CI runs only the performance suite optimized.
- `pnpm run checks:fast` passes with 781 tests in `mara`, as the base. A first run failed in `hosts` `browser_work_counters`, which counted 2 program runs instead of 1 while another worktree ran its performance suite. It passed alone and in the second full run.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,270 tests in source before and after.

Ruled out: `support/entries.rs`, because its entries hold directories and types and follow links, so `unchanged` would compare more than before and the walks would change. `support/run.rs`, because it needs the stats line of `--debug-stats`. A wrapper of the loop in `code` and `relink`, because each caller can pass its prepared command. The entry in `integration-scope.sh` that the findings ask for, because CI derives the suites from the includes.

Seen on the base and left alone: optimized clippy of the `daemon` suite fails on three unused imports in `daemon/deadlines.rs` and `daemon/watches.rs`. The reported audit bugs in the edited files, such as those of `init.rs` and `relink/safety.rs`, keep their behavior.
