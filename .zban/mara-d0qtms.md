---
title: Discover Python tests and match pytest results
status: in-progress
type: feature
priority: critical
tags:
  - p0
  - python
  - test-results
parent: mara-yp4pek
created_at: 2026-12-22T19:20:44Z
---

Use [pytest](https://docs.pytest.org/en/stable/explanation/goodpractices.html) as the proposed runner. Use the shipped Python grammar. Discover test functions, methods on test classes and decorated tests. Exercise fixtures and helpers that should be excluded.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Match parameterized cases to their source declaration, including duplicate method names in different classes. Include skips and a collection error.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
