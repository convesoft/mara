---
title: Hold each repeated piece of the daemon suite's test code once
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:07:38Z
---

## Goal

The `daemon` suite of `mara` holds each repeated piece of test code once, and tests exactly what it tested before.

Mara items: ADR-TEST-SUPPORT-MODULES. No item changes.

## Context

Audit unit `merge:mara-tests/daemon`: 26 findings, and three that the cross-area design handed to it (`mara-tests-13/f11`, `15/f7`, `17/f5`). The shared code stays in `crates/mara/tests/daemon`.

- [ ] Each confirmed duplicate has one copy, and every caller uses it
- [ ] The suite runs the same tests by name as before
- [ ] A broken check in each shared helper fails a named test
