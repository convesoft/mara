---
title: Discover YAML tests and match Helm unittest results
status: todo
type: feature
priority: critical
tags:
  - p0
  - yaml
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-eanggz
created_at: 2026-12-22T19:20:44Z
---

Use [Helm unittest](https://github.com/helm-unittest/helm-unittest) as the proposed runner. Discover named cases in YAML Helm test suites. Ordinary Actions jobs, deployment manifests and steps that launch other runners supply no test declarations.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Use a disposable chart and its JUnit report. Separate identical `it` labels in different suites, and exercise failed assertions.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
