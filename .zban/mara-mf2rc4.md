---
title: Hold every report reader to the same cases in one table
status: in-progress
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

- [ ] One helper builds a runner's arguments by option name, and one builds a row
- [ ] The project helper writes a runner's files only when asked, and one helper for rows runs in a given directory and checks the status
- [ ] The runner table drives these cases: the rows of the real fixture; a malformed, missing, oversized and non-UTF-8 report; a malformed and a missing file of the runner's option; each other runner's option; a file outside the project; another working directory; a repeated case. A case that a runner cannot have is listed with its reason
- [ ] The suite takes the names of the runners from the refusal of an unknown `--reporter`, which names every runner after mara-k4j58r, and fails for a runner without a row. One helper in `crates/mara/tests/support/` reads the names, and mara-vtprgq uses the same one
- [ ] The Apex tests are in the files of the other runners
- [ ] The work counts and the growth check run from one table of name, arguments, file reads and rows, over one set of corpora
- [ ] Every `@mara verifies` marker stays on a test that proves what it proved before

Plain helpers and tables in the existing suites, no test framework. Verifies REQ-READ-TEST-REPORT, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.
