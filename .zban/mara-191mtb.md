---
title: Discover Apex tests and match Salesforce CLI results
status: in-progress
type: feature
priority: high
tags:
  - p1
  - apex
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-6ffhsm
created_at: 2026-12-22T19:20:44Z
---

Use [Salesforce Apex tests](https://developer.salesforce.com/docs/platform/salesforce-cli-reference/guide/cli_reference_apex_run_test.html) as the proposed runner. Discover `@IsTest` methods and legacy `testMethod` declarations. Exclude `@TestSetup` methods and helpers.

- [x] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [x] Use a real `sf apex run test` report from a disposable org. Resolve namespace, class and method, including two classes with the same method name. Keep the fixture replay independent of credentials.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
