---
title: Hold every report reader to the same cases in one table
status: done
type: task
tags:
  - test-results
  - audit
parent: mara-yp4pek
blocked_by:
  - mara-k4j58r
related:
  - mara-n62j92
  - mara-vtprgq
created_at: 2026-12-24T08:30:51Z
closed_at: 2026-12-25T10:21:47Z
---

Goal: each runner of `mara results read` is checked for the same cases from one table, and a case that a runner cannot have says why.

Context: found by the audit of mara-yp4pek at `6721d25`, from a survey of `crates/mara/tests/results/main.rs` (R), `results/apex.rs` (RA), `performance/results.rs` (P) and `performance/results_apex.rs` (PA). Locations are as of that commit; verify each before changing it. The reader refactor comes first, so that it is proven by tests that did not change with it.
- The arguments of `results read` are written once for each runner and suite: R near 128, 149, 723, 906, 990, 1303 and 1536, RA near 11, and eight constants in P and PA. Ten closures build the same row of nine values (R near 156, 622, 744, 925, 1313, 1318, 1554, 1608, RA near 53 and 126).
- `Dir::new` (R near 37) writes nextest's report and metadata into every project, and `command`, `report` and `RUN` mean nextest. The other runners call the free `rows_of`, which takes no directory, so three tests read stdout themselves and do not check the status (R near 959, 1423, 1588).
- One block of six lines tests the required option of Bats, Go and Apex and finds the option by its position, with `drain(5..7)` (R near 977 and 1279, RA near 202). 9 of the 35 pairs of a runner with another runner's option are tried.
- Not tested: a malformed report of Bats; an oversized report of any runner but nextest; a missing or a non-UTF-8 report of any runner but nextest and pgTAP (R near 1526 and 1532); a missing file of `--go-list` or `--sfdx-project`; another working directory for Vitest, pytest, Go and Apex; a repeated case for Bats, pgTAP and Apex.
- Apex has a file of its own in each suite for no technical reason. PA declares `CASES`, `ARGS` and `corpora()` again and generates a second set of corpora.
- P repeats one block of five lines seven times (near 272 to 338) and one call of `check_growth` seven times (near 351 to 371).

The cases follow the list of mara-n62j92: success, failure, missing or conflicting results and an incomplete source.

- [x] One helper builds a runner's arguments by option name, and one builds a row
- [x] The project helper writes a runner's files only when asked, and one helper for rows runs in a given directory and checks the status
- [x] The runner table drives these cases: the rows of the real fixture; a malformed, missing, oversized and non-UTF-8 report; a malformed and a missing file of the runner's option; each other runner's option; a file outside the project; another working directory; a repeated case. A case that a runner cannot have is listed with its reason
- [x] The suite takes the names of the runners from the refusal of an unknown `--reporter`, which names every runner after mara-k4j58r, and fails for a runner without a row. One helper in `crates/mara/tests/support/` reads the names, and mara-vtprgq uses the same one
- [x] The Apex tests are in the files of the other runners
- [x] The work counts and the growth check run from one table of name, arguments, file reads and rows, over one set of corpora
- [x] Every `@mara verifies` marker stays on a test that proves what it proved before

Plain helpers and tables in the existing suites, no test framework. Verifies REQ-READ-TEST-REPORT, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.

## Summary of Changes

- `crates/mara/tests/results/runners.rs` holds one table of the eight runners. Eight tests in `main.rs` run it: the real reports, another working directory, a file outside the project, a repeated case, a malformed report, a missing, oversized or non-UTF-8 report, a missing or malformed file of the option, and the runner's own and each other option (all 35 pairs). `every_runner_is_in_the_table` compares the table with `support/reporters.rs`.
- A case that a runner cannot have is an `Err` with its reason: no option (pytest, Vitest, pg_prove), a malformed report (pg_prove), a malformed file of the option (Bats, LSpec), and a file outside the project (LSpec, which refuses it).
- `command` builds arguments by option name, `row` builds a row, `Dir::with` writes a runner's files, and `Dir::rows_in` runs in a directory and checks the status.
- `performance/results.rs` has one table and one set of corpora for the work counts and the growth check. Both Apex files are gone. The table also checks the path of the first row of each runner, before only of Apex.
- `integration-scope.sh` is unchanged, since only the `results` suite uses `support/reporters.rs`. So the performance suite does not fail for a runner without a row.

Proof: `pnpm run checks` exit 0 (783 functional and 49 optimized performance tests of `mara`). The expected file reads and row counts of all runners are those of the old tests. Temporary edits to the readers, since reverted, made each of the nine table tests and `results_read_counts` fail. They covered nextest, pytest, Go, Bats, pg_prove, LSpec and Apex, and a ninth runner in the source, but not Vitest. No reader changed and no defect was found.

Tests that moved, all with their marker:

- The rows of each runner's real report are in `a_real_report_gives_a_row_for_each_attempt_and_place`. The malformed reports are in `a_malformed_report_prints_no_rows`, and the malformed descriptions in `a_missing_or_malformed_file_of_the_option_prints_no_rows`.
- The missing and foreign options are in `a_runner_needs_its_own_option_and_refuses_that_of_another`.
- `results_read_of_apex_counts` and `results_read_of_apex_growth_per_doubling` are in the tests without `of_apex`.
- `results/` has 23 markers for 28 before, because tests merged.

Ruled out:

- One test for each runner and case through a macro. The assertions name the runner, and plain loops need no framework.
- One rule for the rows read from another directory. The TAP of pg_prove names scripts from the working directory, so the table states these rows for each runner.

After the first review, the table proves again what the tests before it proved:

- Each malformed report and file of an option has a valid control with written rows, where only "not empty" was required before.
- The Bats row writes no `greet.bats`, only its directory, which a base path with `..` needs. `a_bats_report_is_read_with_each_form_of_its_base_path` removes the directory too.
- The repeated case of pg_prove is one name with opposite results in two directories that each hold `a.sql`. `repeated` gives several reports for it.
- The file and line of a nextest or Bats refusal are checked in one piece, and pg_prove is read with a relative `--project`.
- `rows` takes the prefix of the working directory, in place of a second callback.

Proof: with a temporary defect in a reader for each of these checks, since reverted, the restored check failed. They were an extra row for a report of one case (pytest, Vitest), a Bats path only for a file or directory that exists, only the first pg_prove result of a name, a word between file and line, and an ignored relative `--project`.

Ruled out after the review:

- `--reporter=<name>` in the performance table. `several_reports_give_their_rows_in_order_from_any_directory` has that form.
- A file of its own for the expected rows. A runner's entry and its rows would be in two files, and a new runner would need edits in both.
