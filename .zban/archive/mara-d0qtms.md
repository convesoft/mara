---
title: Discover Python tests and match pytest results
status: done
type: feature
priority: critical
tags:
  - p0
  - python
  - test-results
parent: mara-yp4pek
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T11:02:31Z
---

Use [pytest](https://docs.pytest.org/en/stable/explanation/goodpractices.html) as the proposed runner. Use the shipped Python grammar. Discover test functions, methods on test classes and decorated tests. Exercise fixtures and helpers that should be excluded.

- [x] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [x] Match parameterized cases to their source declaration, including duplicate method names in different classes. Include skips and a collection error.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

`queries/python/tests.scm` finds pytest and `unittest` tests. `mara results read --reporter pytest` reads pytest's own JUnit report in its `xunit1` form. The guide is in [test results](../docs/results.mara.md). mara-0byf3r pins the query in the catalog.

Verified with `pnpm run checks`, a committed report of a real pytest 9.2.0 run, and the documented commands in a fresh project with `mara code add python --tests <commit>`. On the test suites of two published packages, every case fitted one test: 2,459 cases of `click` and 1,386 of 1,387 of `attrs`. The other one is a module that skips itself when pytest imports it.

Mara items: REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE, ADR-PYTEST-XUNIT1-REPORT.

## Decisions made

- Use the `xunit1` form of pytest's built-in report, and refuse a report without files (ADR-PYTEST-XUNIT1-REPORT).
- Place a case by its file, line and name only. pytest reports the line of the first decorator, so the declaration of a decorated Python test starts there. The first review found that placing a case also by its classes and name could give a test the pass of another function.
- Add the capture `@test.excluded`, because a query cannot say that a function is outside every other function.
- Count a repeated case as a failed attempt. `pytest-rerunfailures` writes a failed attempt without its failure, so a flaky test would otherwise pass.
- Show the worst result when one case holds several. A skipped test whose fixture then failed is `error`.
- Recognize methods only of classes named `Test…` or with a base class. pytest's configuration is not read.
- Leave a test unplaced when its decorator returns another function without `functools.wraps`.
