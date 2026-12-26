---
title: Remove checks in the mara crate that guard states which cannot occur
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:50:54Z
---

## Goal

Remove the checks in `crates/mara/src` that guard a state that cannot occur. Add no place that can panic and change nothing a user sees. The audit gave 22 findings in 16 files.

A check goes only on one of two grounds: a type rules the state out, or every writer of a private value establishes the invariant. A finding whose removal needs a new `expect` or index stays, with the type that would carry its invariant.

## Tasks

- [ ] Apply the findings that have a ground
- [ ] Record why the others stay
- [ ] Pass `pnpm run checks` with the same count of tests
