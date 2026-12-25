---
title: Make the weak unit tests of the engine crate able to fail
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:54:02Z
closed_at: 2026-12-25T22:01:43Z
---

## Goal

18 findings of the slop audit name unit tests in 13 files of `crates/mara-engine/src` that pass although the behavior they name is broken: loose assertions, loops over a collection that can be empty, assertions behind a condition, and an expected value that the code under test computes. Each of these tests fails when that behavior breaks.

## Scope

Only test modules change. Names and `@mara verifies` markers stay. A finding that needs a change of product code is skipped with its reason.

## Tasks

- [x] Strengthen the tests of the 18 findings
- [x] For each finding, break the product code once: the old test passes, the new test fails, and the product code is restored
- [x] Run each strengthened test ten times
- [x] Run `pnpm run checks:fast` and the comparison views against the base

## Summary of Changes

All 18 findings are applied, in the test modules of 13 files. No product code, test name or marker changes.

- **Breakages.** 55 pairs of a test and a temporary change to the product. In 41 the old test passes and the new one fails.
- **Kept cases.** In seven pairs both tests fail, so the rewrite kept what the old test caught: a parser that loses all items or one, a link of an item to itself, a MID that differs in its last character, an item with only a type, and an `.include` of a declared file in a component. The last is a broken narrative link that names an item.
- **Harmless reorders.** Four pass both tests: three of the facts and one of the scan settings. Another three failed the old tests in `validation/tests.rs`, which were too strict, and pass the new ones.
- **Proof.** `pnpm run checks:fast` passes. `mara-engine` runs the same 233 tests as before. `verification-changes` and `test-changes` against 83dbf520 return only their complete rows. Each strengthened test passed ten times in a row.
- **Ruled out.** Literals for the parser and scanner versions, because each raised version would break the test. The scan test compares them with their constants.
