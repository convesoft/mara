---
title: Clean thirteen small areas of the mara tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:25:04Z
closed_at: 2026-12-25T16:31:53Z
---

## Goal

The authoring, convert, facts, fix, init, mcp, prime, programs, reads, relink, results, support and validation areas of `crates/mara/tests` carry no comment that repeats the code, no dead code, no wrapper that does nothing and no wordy idiom. They test exactly what they test today.

## Context

A full audit at commit `11355cbd` found 82 mechanical findings in 45 files of these areas. No production code and no Mara item changes. Files under `crates/mara/tests/code/` belong to pull request 328 and stay as they are.

## Tasks

- [x] Apply the confirmed findings, or record why one is skipped
- [x] Show that no test, marker or assertion was lost

## Summary of Changes

73 findings are applied in full and one in part. `Daemons` in `support/daemons.rs` lost its `finished` flag and its conditional destructor. `Daemons::kill_once` stays, because its one caller is in `crates/mara/tests/code/main.rs`, which pull request 328 holds. Once that is merged, replace the call with `drop(self.daemons)` and delete the method.

Eight findings are skipped: four redundant clones that the pull request for `clippy::redundant_clone` removes, and four guards for impossible cases that have their own pass.

One helper changed beyond its form: `Daemons::running` compares raw path bytes, so it also finds daemons below a path that is not UTF-8.

## Proof

- `pnpm run checks:fast` passed. `mara:test` ran the same 779 tests before and after, with 26 skipped.
- `mara:test:performance` passed: 49 tests run, 4 skipped. It covers the changed corpus and scaling helpers.
- `verification-changes` and `test-changes` against `10968159` returned only their `complete` rows, with 1,261 tests in source on both sides. No marker was lost or moved.

## Ruled out

- Editing `crates/mara/tests/code/`, which would conflict with pull request 328.
