---
title: Check the lean views and gate for each runner through one helper
status: in-progress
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

- [ ] One helper reads a runner's fixture and gives the states of the linked tests, and one judges several IDs in one process
- [ ] One helper builds a row with any run and line
- [ ] Each runner asserts the gate, a partial run and a stale candidate with its real report, or the test says why it cannot
- [ ] The suite fails for a runner that has no real report here. It takes the names from the refusal of an unknown `--reporter`, which names every runner after mara-k4j58r, with the helper in `crates/mara/tests/support/` that mara-mf2rc4 uses
- [ ] The Apex tests are in `template/results.rs`
- [ ] Every `@mara verifies` marker stays on a test that proves what it proved before

Plain helpers and tables in the existing suite, no test framework. Verifies REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
