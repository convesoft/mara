---
title: Discover Lua tests and match Busted results
status: draft
type: feature
priority: low
tags:
  - p3
  - lua
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-c7k472
  - mara-mf2rc4
  - mara-vtprgq
  - mara-5yge47
created_at: 2026-12-22T19:20:45Z
---

Use [Busted](https://github.com/lunarmodules/busted) as the proposed runner. Discover `it` examples within nested `describe` groups. Exclude hooks and helper functions.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Check repeated example names across groups, pending examples and failures in setup.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
