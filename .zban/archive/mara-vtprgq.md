---
title: Check the lean views and gate for each runner through one helper
status: done
type: task
tags:
  - test-results
  - audit
parent: mara-yp4pek
blocked_by:
  - mara-k4j58r
related:
  - mara-z412bw
created_at: 2026-12-24T08:30:05Z
closed_at: 2026-12-25T10:32:24Z
---

Goal: the tests of `test-results`, `unmatched-cases` and `tests-passed` read each runner's real report through the same helpers, and each runner is held to the same three checks.

Context: found by the audit of mara-yp4pek at `6721d25`, from a survey of `crates/mara/tests/template/results.rs` (T) and `template/results/apex.rs`. Locations are as of that commit; verify each before changing it.
- Each of the eight tests of a real report builds its own arguments of `results read`, its own `states` closure, its own loop over the gate and its own call of `unmatched-cases`. About 350 of their 1,010 lines are copies: `states` near T 983, 1116, 1245, 1390 and 1520, the gate loop near T 915, 1033, 1159, 1297 and 1617. T 1116 and T 1390 are identical.
- `case` (T near 81) fixes the run and the line, so four tests write the row by hand (T near 130, 696, 1650, 1791).
- `gate` (T near 467) judges one ID in each process. pytest calls it 17 times (T near 1033), and pgTAP wrote a call of its own for several IDs, because each run loads the grammar (T near 1461).
- With its real report, nextest asserts no gate, no partial run and no stale candidate, and Vitest only the gate. The other six assert all three.
- nextest alone has no source directory in `crates/mara/tests/fixtures/results/`. Its crate is the inline `NOTES` (T near 262).
- The Apex tests are in a file of their own for no technical reason. The tests of LSpec, which came later, are in T.

The grammar table of `project_in` belongs to mara-z412bw.

- [x] One helper reads a runner's fixture and gives the states of the linked tests, and one judges several IDs in one process
- [x] One helper builds a row with any run and line
- [x] Each runner asserts the gate, a partial run and a stale candidate with its real report, or the test says why it cannot
- [x] The suite fails for a runner that has no real report here. It takes the names from the refusal of an unknown `--reporter`, which names every runner after mara-k4j58r, with the helper in `crates/mara/tests/support/` that mara-mf2rc4 uses
- [x] The Apex tests are in `template/results.rs`
- [x] Every `@mara verifies` marker stays on a test that proves what it proved before

Plain helpers and tables in the existing suite, no test framework. Verifies REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

- Every test of a real report in `template/results.rs` copies its fixture with `sources`, `linked` and `beside`, reads it with `read`, and gives its rows to `hold`. A row is contract, path, line, declaration, case and state. `hold` compares the states and the unmatched cases, then runs the three checks: the gate of every contract in one process, a partial run, and a stale candidate, for which every test that had a case must be `stale`.
- `gates` judges several IDs in one process, and `gate` is its use for one. `case_in` builds a row with any run, candidate and line, and `case` uses it.
- `every_runner_has_a_test_of_its_real_report` compares the runners that `support/reporters.rs` reads with a table of the eight tests. `integration-scope.sh` selects `template` as well as `results` for that helper.
- nextest's crate is in `fixtures/results/nextest`. Its files end in `.txt`, because this repository's Mara indexes `crates/**/*.rs` and would report their markers and tests as its own. `nextest.xml` and `metadata.json` are unchanged.
- The Apex tests are in `template/results.rs`.

Proof: `pnpm run checks:fast` exit 0 (792 nextest cases of `mara`).
- The expected rows are those that the unchanged tests at 7450d98b read, dumped with a temporary edit of `results()` while their own assertions passed.
- All 22 test names are kept and one is new. Every `@mara` marker is on the same test. nextest's test gains REQ-LEAN-TEST-GATE, which it now proves.
- cargo-nextest 0.9.152 with two retries, run on a copy of the new crate, gives the cases and outcomes of `nextest.xml`, and `cargo metadata` gives `metadata.json`. Only times, IDs and the text of messages differ, as the report is older than the markers. The original source of the flaky test was not kept, so its body is new.
- Temporary edits, each reverted: a gate that ignores failed tests, a gate that ignores an incomplete source, and a stale case shown as `not_run` each fail all eight tests, at the assertion of that check. A ninth runner in `runners.rs` fails only the new test.

No check showed a defect. No other runner was run again: their fixtures are unchanged.

Ruled out:
- A new nextest report. The `results` suite asserts the run ID of the present one, and its cases are the same.
- Fixture sources that end in `.rs`, for the reason above, and an exception in `.mara/config.toml` for them.
- Markers in the Bats and pgTAP sources. Neither runner is installed to show that its report stays the same, so `link` adds them in the test, as before.
- One table that holds every runner's rows. A row without a test would pass, so the table names the tests.

## Review of the first head

The review found one lost check: a contract that `tests-passed` judged twice went unnoticed. `gates` now requires one item for each contract, and a repeated item failed all eight tests of a real report. `hold` also reads the columns of a row and no longer splits the joined text, so a case name can hold `|`, and in a partial run a contract that does not pass must be `failed` or `unavailable`.
