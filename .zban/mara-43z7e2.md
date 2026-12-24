---
title: Discover C tests and match cmocka results
status: draft
type: feature
priority: low
tags:
  - p3
  - c
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-0jhna4
  - mara-mf2rc4
  - mara-vtprgq
  - mara-5yge47
created_at: 2026-12-22T19:20:45Z
---

Use [cmocka](https://cmocka.org/) as the proposed runner. Identify registered tests and their owning C functions. Exclude fixtures, unregistered helpers and group setup.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Match a real cmocka report to registrations in multiple groups. Check duplicate static names in different translation units and a setup error.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
