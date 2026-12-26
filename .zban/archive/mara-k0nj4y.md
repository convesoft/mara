---
title: Make weak checks of the hosts tests fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
related:
  - mara-jwwsmz
created_at: 2026-12-26T11:00:07Z
closed_at: 2026-12-26T11:46:36Z
---

## Goal

Checks in the `hosts` suite of the `mara` crate pass today even when the behavior they name is broken. After this change each of them fails when it breaks. Only test files change.

## Context

The repository audit listed them as `node-host-tests-01/f8`, `node-host-tests-02/f2`, `f4` and `f7`, `node-host-tests-03/f1` and `f2`, and `node-host-tests-04/f16`. `pairMids` in `support/hosts.ts` gets the repair that mara-jwwsmz gave `pair_mids` in `support/parity.rs`.

They cover REQ-UNAVAILABLE-NOT-PARTIAL, REQ-WORK-FOLLOWS-CHANGE, REQ-BROWSER-LOCAL-WORKSPACE, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-NODE-LIBRARY, REQ-FIRST-CALL-IN-PROCESS and REQ-WRITERS-SERIALIZED. No contract changes.

The swallowed errors in `node.rs`, `pausedAt`, `fixture` and `support/library-child.mts`, and the guard on `status` in `library/daemon.test.ts`, belong to a later issue.

## Tasks

- [x] Strengthen the assertions that the findings name, and `pairMids`.
- [x] Break the product code for each one, and see the old test pass and the new one fail.
- [x] Run each strengthened test ten times in a row.

## Summary of Changes

Each helper now says which ending a test expects.

- `node-host-tests-04/f16`, `02/f4`: `Compared.request` requires success on both hosts, or with `error` a rejection on both with that code. The tests of `workspace`, `programs` and `unavailable` that expect a failure name its code.
- `02/f2`: `stats` requires that the call succeeded. No call of the module expects a failure.
- `01/f8`: each reply that rests on code must hold its own `unavailable-grammar` diagnostic, and the error of an edit is no diagnostic. The request for line 5000000000 is the exception: it fails with `unknown-node` and no diagnostics.
- `02/f7`: the daemon's count must rise by one for the first and for the second read, and the second must do no work. A refused concurrent write must have the code `changed-file`, as in the MCP test, and the CLI must exit with 0 or 1.
- `03/f1`: init and convert must succeed. Without a daemon of the package they must start none, and a running one must serve none of them. An unbound client must read the new directory after `chdir`.
- `03/f2`: the assertion on the path that `install` always returns is gone.
- `pairMids` pairs valid MIDs only, and a `:mid:` value of a 0.3.0 item has no pair, as in `support/parity.rs`.

## Proof

- For each strengthened check the product code was broken in source and restored. The named old test passed and the new one failed.
- `03/f2` has no break, because no product change could fail that assertion.
- No hosts test compares a 0.3.0 project through `pairMids`, so its `:mid:` half was shown with a temporary test that calls it on the old and the new code.
- The eight affected hosts tests passed 10 of 10 runs.
- `pnpm run checks:fast` passes with the same 800 tests of `mara` by name as the base `49b46e88`.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: a diagnostic for the line 5000000000, because direct mode gives none. Requiring that a Node create succeeds in every run, because REQ-WRITERS-SERIALIZED allows a refusal.
