---
title: State each runner's report facts once in the results contract
status: in-progress
type: task
tags:
  - test-results
  - audit
parent: mara-yp4pek
blocked_by:
  - mara-k4j58r
created_at: 2026-12-24T08:30:12Z
---

Goal: `docs/results.mara.md` states what Mara reads from each runner in one table, and its requirement for reading reports names no single runner.

Context: found by the audit of mara-yp4pek at `6721d25`. The page grew by one runner at a time.
- REQ-READ-TEST-REPORT speaks of "cases that no known crate declares" and of "the crate description". These are nextest's words, and the requirement covers eight runners.
- "Report rows" names the runners inside the cells of `run`, `case` and `path` and in 14 bullets below the table.
- "Read the states" lists the cases of single runners inside the cells of `no_declaration` and `unknown_file`.

The maintainer agreed on 2026-12-24 to reword REQ-READ-TEST-REPORT. Its obligation stays: every case and attempt has rows, and a report or runner file that cannot be read, is malformed or lacks a required value fails the operation without rows. Show the old and the new text in the pull request.

- [ ] REQ-READ-TEST-REPORT names reports, the file that a runner's option supplies and required values, and no crate
- [ ] One table has a row for each runner: its report, its option, what `run` holds, the form of `case`, whether it gives a line, what makes an attempt, and its case for a failure outside tests. The cells and bullets that repeat these facts are gone, and the guides link to the table
- [ ] The cells of `no_declaration` and `unknown_file` state the rule and link to the table
- [ ] A section says what a new runner adds: its entry in the runner table of mara-k4j58r with a decoder and a placing, a profile for an XML report, its rows in the tables of reader cases and lean views, and its row in this table. AGENTS.md links to it
- [ ] `project fix`, `schema validate` and `project validate` pass with the worktree's `mara`, and `query view enforcement-map` shows no check that was lost

Documents REQ-READ-TEST-REPORT. Changes no behavior.
