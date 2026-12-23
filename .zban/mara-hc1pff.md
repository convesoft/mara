---
title: Discover Go tests and match results from go test
status: in-progress
type: feature
priority: high
tags:
  - p1
  - go
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-na43ff
created_at: 2026-12-22T19:20:44Z
---

Use [go test](https://pkg.go.dev/cmd/test2json) as the proposed runner. Discover Go tests in `_test.go` files. Exercise `TestMain`, helpers, named `t.Run` subtests and table-driven cases.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Use `go test -json` across packages with identical function names. Account for parent and subtest events, skipped tests and a package failure outside a test.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
