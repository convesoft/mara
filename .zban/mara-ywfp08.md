---
title: Discover C# tests and match NUnit results
status: draft
type: feature
priority: low
tags:
  - p3
  - csharp
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-1dnkc9
  - mara-mf2rc4
  - mara-vtprgq
  - mara-5yge47
created_at: 2026-12-22T19:20:45Z
---

Use [NUnit](https://docs.nunit.org/articles/nunit/running-tests/Console-Runner.html) as the proposed runner. Discover `[Test]` and `[TestCase]` methods in fixtures. Exclude setup and teardown methods.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Read NUnit XML from a real run. Exercise parameterized cases, custom display names, duplicate short names in separate namespaces and ignored tests.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
