---
title: Make weak checks of the hosts tests fail when the behavior they name breaks
status: in-progress
type: task
tags:
  - slop-audit
related:
  - mara-jwwsmz
created_at: 2026-12-26T11:00:07Z
---

## Goal

Checks in the `hosts` suite of the `mara` crate pass today even when the behavior they name is broken. After this change each of them fails when it breaks. Only test files change.

## Context

The repository audit listed them as `node-host-tests-01/f8`, `node-host-tests-02/f2`, `f4` and `f7`, `node-host-tests-03/f1` and `f2`, and `node-host-tests-04/f16`. `pairMids` in `support/hosts.ts` gets the repair that mara-jwwsmz gave `pair_mids` in `support/parity.rs`.

They cover REQ-UNAVAILABLE-NOT-PARTIAL, REQ-WORK-FOLLOWS-CHANGE, REQ-BROWSER-LOCAL-WORKSPACE, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-NODE-LIBRARY, REQ-FIRST-CALL-IN-PROCESS and REQ-WRITERS-SERIALIZED. No contract changes.

The swallowed errors in `node.rs`, `pausedAt`, `fixture` and `support/library-child.mts`, and the guard on `status` in `library/daemon.test.ts`, belong to a later issue.

## Tasks

- [ ] Strengthen the assertions that the findings name, and `pairMids`.
- [ ] Break the product code for each one, and see the old test pass and the new one fail.
- [ ] Run each strengthened test ten times in a row.
