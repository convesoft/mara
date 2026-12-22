---
title: Discover Lean 4 tests and match LSpec results
status: todo
type: feature
tags:
  - p2
  - lean
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-tbn7kd
created_at: 2026-12-22T19:20:44Z
---

Use [LSpec](https://github.com/argumentcomputer/LSpec) as the proposed runner. Identify named LSpec tests within groups. Exclude theorems, proof commands and ordinary definitions from test declarations.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Capture an actual LSpec run with repeated names across groups. Establish which output identifies each case before choosing the reader. A build or proof alone supplies no passing case.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
