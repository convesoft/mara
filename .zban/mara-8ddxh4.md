---
title: Make the daemon suite's weak tests fail when the behavior they name breaks
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:38:31Z
---

## Goal

Each of the 18 weak tests that the audit found in the `daemon` suite of `mara` fails when the behavior it names breaks.

Mara items whose tests change: REQ-BROWSER-ACCESS-AUTHORIZED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-NEVER-STALE, REQ-FIRST-CALL-IN-PROCESS, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-INTERRUPTED-EDIT-LOSES-NOTHING, ADR-ON-DEMAND-DAEMON. No item changes.

## Context

Audit unit `strengthen:mara-tests/daemon`: 18 findings in eight files of `crates/mara/tests/daemon`. Only tests change. No timeout, deadline, retry count or poll interval changes, and no new check depends on timing.

- [ ] Each finding is confirmed in the code, and its test asserts the missed behavior
- [ ] For each finding, a change to the product passes the old test and fails the new one
- [ ] Each strengthened test passes ten times in a row, at least three of them beside another build or test run
- [ ] The suite runs the same tests by name as before
