---
title: Make weak tests of the template suite fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
related:
  - mara-8ddxh4
created_at: 2026-12-25T22:34:05Z
closed_at: 2026-12-25T22:40:12Z
---

## Goal

Tests of the `template` suite of the `mara` crate pass today even when the shipped rules, or the code that runs them, break the behavior they name. After this change each of them fails when it breaks. Only test files change.

## Context

The repository audit listed them as `mara-tests-40/f2`, `f3` and `f7`, `mara-tests-41/f1`, `f2` and `f3`, `mara-tests-42/f5` and `mara-tests-43/f1`. The findings of the other small suites are in mara-jwwsmz.

They cover REQ-TEMPLATE-ACCEPTANCE-RULES, REQ-TEMPLATE-GATES-PROVE-READINESS, ADR-RESULTS-BOUND-TO-BOTH-REVISIONS, REQ-LEAN-ENFORCEMENT, REQ-LEAN-CHANGE-IMPACT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-EXECUTION and REQ-EXPLAIN-OUTCOMES. No contract changes.

## Tasks

- [x] Strengthen the assertions that the eight findings name.
- [x] Break the rules or the product code for each one, and see the old test pass and the new one fail.
- [x] Run each strengthened test ten times in a row.

## Summary of Changes

- `40/f2`: each comparison view exits with status 0 and has `complete` in its `outcome` column.
- `40/f3`: the report names the absent atom `source_complete("code")`, not any atom of that relation.
- `40/f7` and `41/f2`: `Project::validate` requires each diagnostic to be an error, so an invariant that becomes a warning fails.
- `41/f1`: `Project::rows` refuses a repeated row, for every query and view. The flat and the nested request must both exit with status 0.
- `41/f3`: `Project::report` requires a proof object for each row and returns the rows in the form of `Project::gate`, which compares them with its own.
- `42/f5`: a stale failure on incomplete input must be unavailable too. The stale passes stay.
- `43/f1`: the rows for two candidates and for an empty report are compared in full, the path of each row is checked, and no two runners in `REAL_REPORTS` share a test. `hold` requires its caller to be the test registered for the runner that it reads.

## Proof

- For each finding a shipped rule, its configuration or the code that runs it was broken in source, one break at a time, and restored. The old test passed and the new one failed.
- No product change breaks the list `REAL_REPORTS`, so its proof is a wrong entry in a copy of the old and of the new test.
- The suite passed 10 of 10 runs.
- `pnpm run checks:fast` passes, with the same 781 tests of `mara` by name as the base.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: running the eight report tests again from the list, because each would then run twice.
