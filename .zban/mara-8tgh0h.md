---
title: Make weak tests of the template suite fail when the behavior they name breaks
status: in-progress
type: task
tags:
  - slop-audit
related:
  - mara-8ddxh4
created_at: 2026-12-25T22:34:05Z
---

## Goal

Tests of the `template` suite of the `mara` crate pass today even when the shipped rules, or the code that runs them, break the behavior they name. After this change each of them fails when it breaks. Only test files change.

## Context

The repository audit listed them as `mara-tests-40/f2`, `f3` and `f7`, `mara-tests-41/f1`, `f2` and `f3`, `mara-tests-42/f5` and `mara-tests-43/f1`. The findings of the other small suites are in mara-jwwsmz.

They cover REQ-TEMPLATE-ACCEPTANCE-RULES, REQ-TEMPLATE-GATES-PROVE-READINESS, ADR-RESULTS-BOUND-TO-BOTH-REVISIONS, REQ-LEAN-ENFORCEMENT, REQ-LEAN-CHANGE-IMPACT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-EXECUTION and REQ-EXPLAIN-OUTCOMES. No contract changes.

## Tasks

- [ ] Strengthen the assertions that the eight findings name.
- [ ] Break the rules or the product code for each one, and see the old test pass and the new one fail.
- [ ] Run each strengthened test ten times in a row.
