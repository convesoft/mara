---
title: Compare and report every test in lean, linked or not
status: done
type: feature
priority: high
related:
  - mara-sbf41e
created_at: 2026-12-23T07:12:10Z
closed_at: 2026-12-23T07:27:55Z
---

`verification-changes` names lost links and `test-results` shows linked tests. A test that no contract links can disappear, or stay in source where its runner no longer finds it, without a row. Projects now rebuild this from the export.

Implements `REQ-LEAN-TEST-CHANGES` in [compare revisions](../docs/comparison.mara.md) and `REQ-LEAN-TEST-EXECUTION` in [test results](../docs/results.mara.md).

## Tasks

- [x] `test-changes` compares all tests with an exported baseline: removed, fewer, moved and unclear ones, with the place on both sides, or the reasons why nothing can be compared.
- [x] `test-execution` shows the result of every test for one candidate and says when evidence is missing.
- [x] `verification-changes` and `tests-passed` keep their meaning.
- [x] Both views have work-counter and scaling tests.

Which moves or missing tests block a change is the policy of a project, not of the template.

## Summary of Changes

- `test-changes` compares all tests with an exported baseline: `test-removed`, `test-reduced` and `test-shortfall` are `loss`, `test-moved` is `review`, `test-unclear` is `ambiguous`.
- `test-execution` shows the results of every test for one candidate and names missing evidence: the candidate, complete results, code or documents.
- `verification-changes` and `tests-passed` keep their columns and outcomes.
- Work-counter and growth tests are in `crates/mara/tests/performance/lean.rs`. The findings of an independent review are fixed, and `pnpm run checks` passes.

## Decisions made

- Tests are compared by count per file, suites and name, and a clear move is `review` (ADR-TESTS-BY-COUNT).
- More missing tests than new ones are a `loss` of their own, so that one new test cannot hide several lost ones (ADR-TESTS-BY-COUNT).
- Missing evidence is a row, and there is no gate over all tests (ADR-ALL-TESTS-IN-A-VIEW).
