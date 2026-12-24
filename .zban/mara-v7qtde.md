---
title: Discover Java tests and match JUnit Jupiter results
status: draft
type: feature
priority: low
tags:
  - p3
  - java
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-vpq4z7
  - mara-mf2rc4
  - mara-vtprgq
  - mara-5yge47
created_at: 2026-12-22T19:20:45Z
---

Use [JUnit Jupiter](https://docs.junit.org/current/running-tests/console-launcher.html) as the proposed runner. Discover `@Test` and `@ParameterizedTest` methods including `@Nested` classes. Exclude lifecycle methods.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Use the JUnit Platform Console Launcher with Jupiter. Exercise custom display names, repeated method names across packages, disabled tests and failing parameter instances.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
