---
title: Discover Bash and POSIX sh tests and match ShellSpec results
status: todo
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

Use [ShellSpec](https://github.com/shellspec/shellspec) as the proposed runner. Recognize examples inside nested `Describe` and `Context` blocks. Keep setup hooks and ordinary commands out of the test list.

- [ ] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [ ] Run the fixture under Bash and a POSIX shell. Distinguish repeated example names by group and file, and exercise a pending example.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [ ] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.
