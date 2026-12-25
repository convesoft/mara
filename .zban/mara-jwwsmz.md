---
title: Make weak tests of five small mara suites fail when the behavior they name breaks
status: in-progress
type: task
tags:
  - slop-audit
related:
  - mara-8ddxh4
created_at: 2026-12-25T22:20:50Z
---

## Goal

Tests of the suites `programs`, `facts`, `validation` and `version` of the `mara` crate, and the MID pairing that `mcp` and `daemon` share, pass today even when the behavior they name is broken. After this change each of them fails when it breaks. Only test files change.

## Context

The repository audit listed them as `mara-tests-27/f6`, `mara-tests-28/f1`, `f4`, `f5`, `f6`, `f8` and `f9`, `mara-tests-29/f2`, `mara-tests-30/f1` and `f5`, `mara-tests-17/f15`, `mara-tests-38/f7`, `mara-tests-44/f3` and `mara-tests-45/f7`, `f8` and `f10`. The findings of the `template` suite have their own issue.

They cover REQ-EXPLAIN-OUTCOMES, REQ-PROGRAM-FAULTS-REPORTED, REQ-PROGRAMS-ONLY-COMPUTE, REQ-OUTPUT-FILE and REQ-CLI-MCP-PARITY. No contract changes.

## Tasks

- [ ] Strengthen the assertions that the 16 findings name.
- [ ] Break the product code for each one, and see the old test pass and the new one fail.
- [ ] Run each strengthened test ten times in a row.
