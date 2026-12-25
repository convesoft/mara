---
title: Remove the noise that the slop audit found in the template tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:50:20Z
closed_at: 2026-12-25T18:14:35Z
---

## Goal

The `template` test code in `crates/mara/tests/template` has no comment that repeats the code, no wrapper that does nothing and no needless copies. Every test still proves what it proves today.

## Context

The slop audit confirmed 12 mechanical findings in `changes.rs`, `code.rs`, `invariants.rs`, `main.rs`, `readiness.rs` and `results.rs`. The change implements no Mara item. It keeps every test, assertion and `@mara` marker.

The audit also reported weak assertions in these files, such as the affected-path check of `test_findings` in `changes.rs` and the severity check of `Project::validate` in `main.rs`. Fixing them changes what a test asserts, so they stay as they are here.

## Tasks

- [x] Apply the confirmed findings
- [x] Compare the tests, markers and test counts with the base

## Summary of Changes

All 12 findings are applied, and the test files are 61 lines shorter. Expected rows are compared as literals, owned strings are no longer copied twice, and the comments that were wrong now match the code.

Proof at e1f7edb6, against the base 003f3f8a:

- `pnpm run checks:fast` passes. The `mara` suite runs the same 779 tests as at the base.
- `verification-changes` and `test-changes` return only their `complete` row. No marker is lost or moved.
- `project validate` on the readiness fixture reports errors only at REQ-NONE and RISK-L, which its comment now names.

The first run of `checks:fast` failed in `pgtap_assertions_and_test_functions_are_tests_that_own_their_markers` of the `code` suite, which got no rows. The test passed at the base and in the rerun without changes. The cause is not established.

Ruled out: strengthening the weak assertions here, because that changes what the tests assert.
