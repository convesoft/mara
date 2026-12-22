---
title: Discover SQL and PostgreSQL tests and match pgTAP results
status: todo
type: feature
priority: high
tags:
  - p1
  - sql
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-0ynmp5
created_at: 2026-12-22T19:20:44Z
---

Use [pgTAP](https://pgtap.org/pg_prove.html) as the proposed runner. Find pgTAP tests in SQL scripts and PostgreSQL test functions. Distinguish test statements from setup, planning and cleanup.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Run `pg_prove` against a disposable PostgreSQL database. Preserve TAP case identity for repeated descriptions, failed assertions, skips and an aborted plan.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
