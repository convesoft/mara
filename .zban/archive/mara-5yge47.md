---
title: State each runner's report facts once in the results contract
status: done
type: task
tags:
  - test-results
  - audit
parent: mara-yp4pek
blocked_by:
  - mara-k4j58r
created_at: 2026-12-24T08:30:12Z
closed_at: 2026-12-25T10:14:15Z
---

Goal: `docs/results.mara.md` states what Mara reads from each runner in one table, and its requirement for reading reports names no single runner.

Context: found by the audit of mara-yp4pek at `6721d25`. The page grew by one runner at a time.
- REQ-READ-TEST-REPORT speaks of "cases that no known crate declares" and of "the crate description". These are nextest's words, and the requirement covers eight runners.
- "Report rows" names the runners inside the cells of `run`, `case` and `path` and in 14 bullets below the table.
- "Read the states" lists the cases of single runners inside the cells of `no_declaration` and `unknown_file`.

The maintainer agreed on 2026-12-24 to reword REQ-READ-TEST-REPORT. Its obligation stays: every case and attempt has rows, and a report or runner file that cannot be read, is malformed or lacks a required value fails the operation without rows. Show the old and the new text in the pull request.

- [x] REQ-READ-TEST-REPORT names reports, the file that a runner's option supplies and required values, and no crate
- [x] One table has a row for each runner: its report, its option, what `run` holds, the form of `case`, whether it gives a line, what makes an attempt, and its case for a failure outside tests. The cells and bullets that repeat these facts are gone, and the guides link to the table
- [x] The cells of `no_declaration` and `unknown_file` state the rule and link to the table
- [x] A section says what a new runner adds: its entry in the runner table of mara-k4j58r with a decoder and a placing, a profile for an XML report, its rows in the tables of reader cases and lean views, and its row in this table. AGENTS.md links to it
- [x] `project fix`, `schema validate` and `project validate` pass with the worktree's `mara`, and `query view enforcement-map` shows no check that was lost

Documents REQ-READ-TEST-REPORT. Changes no behavior.

## Summary of Changes

- `docs/results.mara.md` has one table of what Mara reads from each runner. The columns of the rows, `no_declaration`, `unknown_file` and every guide link to it. Facts that only one guide needs, as refusals, moved to that guide.
- REQ-READ-TEST-REPORT names no runner. It stays Accepted with the same obligation.
- The section "Add a runner" lists the parts of a new runner, and AGENTS.md links to it. It names the two tables of tests by purpose and suite. mara-mf2rc4 and mara-vtprgq build them.
- Checked against the readers, the old text was wrong or silent in four places. A Go package that never ended gives a case only when no test failed or was cut off. A script of `pg_prove` whose plan skips everything gives a `skipped` case. Only a `pass` before another attempt of pytest becomes `fail`. A failure of pytest itself is the case `pytest::internal`. The tests of the readers expect all four, so the code is right.

Proof: `pnpm run checks:fast` exit 0. With the worktree's `mara`, `project fix` finds nothing to fix, and `schema validate` and `project validate` give 0 errors and 0 warnings. All 171 rows of `query view enforcement-map` are the same bytes at `8081aa6f` and after the change.

Ruled out:

- Refusals in the table. Only one runner has each, and a ninth column would repeat the guides.
- The profile's XPath forms among the rows. Only the author of a new runner needs them, so they are in "Add a runner".

## Review of the first head

The review found three false statements in the new text, now corrected: Mara reads no file of `--source` or `--base-path`, cases of `rstest` and `test-case` count for their function, and only a plan that skips everything gives a `skipped` script. The time of a Go run and the warning about a pytest case that runs twice are corrected too.

The second review corrected three more statements: each `--source` has to be a file in the project, an attempt is a result that Mara takes from the report and not always one execution, and Mara refuses a pytest report whose cases all lack a file.

The third review compared every cell and new sentence with the readers. It corrected when a nextest case is `no_declaration`, what `unknown_file` means, when Mara refuses a Vitest report without locations, the name of a pytest case whose function is in another file, and the example of a failed Vitest hook.
