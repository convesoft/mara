---
title: Discover Bats tests and match their results to shell checks
status: in-progress
type: feature
priority: critical
tags:
  - p0
  - shell
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-1rp5fe
created_at: 2026-12-22T19:20:44Z
---

Use [Bats](https://bats-core.readthedocs.io/en/stable/writing-tests.html) for Bash and POSIX sh projects. Bats runs the suite in Bash. The tests invoke scripts with the appropriate interpreter.

- [ ] Include `.bats` files in discovery. Attach a preceding `@mara verifies` marker to the named `@test` block. Exclude setup, teardown, helpers and test-like text inside strings.
- [ ] Run a Bats suite that exercises both a Bash script and a POSIX sh script. Import its [JUnit report](https://bats-core.readthedocs.io/en/stable/usage.html). Exercise identical titles in different files and a skipped test.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, skipped, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.
- [ ] File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
