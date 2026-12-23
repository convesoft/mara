---
title: Discover Apex tests and match Salesforce CLI results
status: done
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
closed_at: 2026-12-23T19:07:17Z
---

Use [Salesforce Apex tests](https://developer.salesforce.com/docs/platform/salesforce-cli-reference/guide/cli_reference_apex_run_test.html) as the proposed runner. Discover `@IsTest` methods and legacy `testMethod` declarations. Exclude `@TestSetup` methods and helpers.

- [x] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [x] Use a real `sf apex run test` report from a disposable org. Resolve namespace, class and method, including two classes with the same method name. Keep the fixture replay independent of credentials.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

- `queries/apex/tests.scm` finds methods with `@IsTest` or `testMethod`, with their class as the suite.
- `results read --reporter apex --sfdx-project <file>` reads the JSON report of `sf apex run test` and places each case in `<class>.cls` of the package directories.
- The guide, the report rows and ADR-SALESFORCE-JSON-REPORT are in `docs/results.mara.md`.
- The fixtures come from real runs of the Salesforce CLI 2.162.7 in scratch orgs: a whole run, a class that does not compile, and a synchronous run with a namespace. The user, org and host in them are replaced. The scratch org of the first two is deleted.
- A lean project reads those reports in `a_real_apex_report_gives_each_contract_the_results_of_its_own_tests`: only the passing linked tests pass the gate. Failed, missing, ambiguous and stale ones do not.
- mara-q93rte pins the query in the catalog.

Not seen in a real report: the outcome `Skip`. A small written report tests it.

## Decisions made

- JSON and not JUnit, and class and method and not `FullName` (ADR-SALESFORCE-JSON-REPORT).
- `--sfdx-project` is required. Mara lists its package directories to find the classes, and ignores the case of file names as Apex ignores the case of class names.
- A class in two package directories gives a row for each file, so its tests are `ambiguous`.
- An unknown outcome refuses the report.
