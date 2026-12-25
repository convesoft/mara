---
title: Hold each repeated helper of the small mara test suites once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:58:48Z
closed_at: 2026-12-25T22:00:05Z
---

Outcome: the suites `authoring`, `convert`, `fix`, `programs`, `reads` and `relink` of `mara` and `crates/mara/tests/support/corpus.rs` hold each repeated helper and test body once, and every test still fails in each case in which it failed before.

First half of the slop audit's row `merge-small-mara-tests-areas`. Findings: mara-tests-01/f4, mara-tests-01/f13, mara-tests-02/f2, mara-tests-02/f6, mara-tests-02/f7, mara-tests-09/f11, mara-tests-10/f14, mara-tests-11/f3, mara-tests-11/f4, leads-01/f3, mara-tests-18/f12, mara-tests-18/f13, mara-tests-18/f14, mara-tests-28/f2, mara-tests-29/f3, mara-tests-30/f8, mara-tests-31/f4, mara-tests-32/f3, mara-tests-32/f4, mara-tests-34/f4, mara-tests-37/f6.

Mara item: ADR-TEST-SUPPORT-MODULES (unchanged).

- [x] Each caller of a removed copy uses the shared helper
- [x] The log of every `mara` child is equal before and after, except for the runs removed on purpose
- [x] Each shared helper, when broken, fails a named test in each suite that uses it

## Summary of Changes

All 21 findings are merged. No test, `@mara` marker or Mara item changes.

- `authoring`: `retry_changes_nothing` holds the repeated retry of an update, and two checks use `Run::refused`.
- `convert`: `report::stop_at` stops the corpus conversion too, `assert_stopped_at` checks the concurrent change against a base with that change, `links_project` and `assert_mention_kept_in_guide_link` hold the shared setup and check of the link tests, and `report.rs` takes `SCHEMA` from `writes.rs`.
- `fix`: `Project::stays_fixed` holds the check that a second fix changes nothing, used four times.
- `programs`: `process_in` holds the one scan of `/proc`. `negation_records_components_and_eqrel_are_explained` checks each report where it runs it, so three reports no longer run twice.
- `reads`: `line_of` and `nodes::get` replace their copies.
- `relink`: `refused_after_change` loses its check for temporary files, because the list of changed paths before it already holds every new file.
- `support/corpus.rs`: the stress project takes its MIDs from `Hub::mid`.

What differs from before:

- The two checks that now use `Run::refused` also require exit status 1. The one in `refuses_an_edit_whose_file_changed_at_either_pause` prints the command and its result on failure, but no longer the number of the pause.
- `refuses_to_clear_what_every_item_or_its_type_needs` keeps only the required field of a design. `suggests_relation_commands_only_for_forward_keys_on_this_source` already clears `satisfies` and `colour` of the same item, with the same refusal and the same check for unchanged files.
- `removes_that_row_and_nothing_else` compares the last document with the original once instead of twice.

Proof against the base `0c72cf8a`:

- A temporary log in `main` recorded the arguments, environment, directory and exit status of each `mara` child, by test. After replacing random directory names, MIDs and the hashes that depend on them, the logs of these six suites are equal except for the runs removed on purpose: two updates in `authoring`, and three reports with their six validations in `programs`. One `authoring` test runs its children at once, so its records were compared sorted.
- The log broke four tests, before and after alike, because they limit the file size of their children: `fix` `an_interrupted_fix_leaves_each_file_old_or_new_and_reports_what_is_left`, `convert` `stops::stopped_by_the_file_size_limit_at_each_file_then_rerun` and both `relink` `interrupted::stops_a_*` tests. Their logs are partial. They pass without the log.
- Each shared helper was broken once and the file restored. Failing tests per break: `authoring` `retry_changes_nothing` 2, `Run::refused` 16; `convert` `stop_at` 4, `assert_stopped_at` 3, `links_project` 7, `assert_mention_kept_in_guide_link` 2, `SCHEMA` 5; `fix` `stays_fixed` 3; `programs` `process_in` 2 when it finds nothing and 5 when it finds any process, each moved check of the explain test 1; `reads` `line_of` 9, `nodes::get` 7; `performance` `Hub::mid` 2.
- `pnpm run checks:fast` passes with 781 tests in `mara`, the same by name as the base. `verification-changes` and `test-changes` return only their `complete` row, with 1,276 tests in source before and after. No marker is lost or moved.

Ruled out: `processes_in`, which returned process IDs, as the shared scan, because no caller reads the IDs and the deadline tests report the directory.

Reported audit bugs in the edited code keep their behavior: `programs/interrupt.rs` can pass when the evaluation runs until its own deadline, and `convert/corpus.rs` skips its check of a next file that the base does not have.
