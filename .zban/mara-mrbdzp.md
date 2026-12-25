---
title: Make the weak unit tests of the engine crate able to fail
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:54:02Z
---

## Goal

18 findings of the slop audit name unit tests in 13 files of `crates/mara-engine/src` that pass although the behavior they name is broken: loose assertions, loops over a collection that can be empty, assertions behind a condition, and an expected value that the code under test computes. Each of these tests fails when that behavior breaks.

## Scope

Only test modules change. Names and `@mara verifies` markers stay. A finding that needs a change of product code is skipped with its reason.

## Tasks

- [ ] Strengthen the tests of the 18 findings
- [ ] For each finding, break the product code once: the old test passes, the new test fails, and the product code is restored
- [ ] Run each strengthened test ten times
- [ ] Run `pnpm run checks:fast` and the comparison views against the base
