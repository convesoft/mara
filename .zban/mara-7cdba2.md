---
title: Remove the noise that the slop audit found in the template tests
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:50:20Z
---

## Goal

The `template` test code in `crates/mara/tests/template` has no comment that repeats the code, no wrapper that does nothing and no needless copies. Every test still proves what it proves today.

## Context

The slop audit confirmed 12 mechanical findings in `changes.rs`, `code.rs`, `invariants.rs`, `main.rs`, `readiness.rs` and `results.rs`. The change implements no Mara item. It keeps every test, assertion and `@mara` marker.

The audit also reported weak assertions in these files, such as the affected-path check of `test_findings` in `changes.rs` and the severity check of `Project::validate` in `main.rs`. Fixing them changes what a test asserts, so they stay as they are here.

## Tasks

- [ ] Apply the confirmed findings
- [ ] Compare the tests, markers and test counts with the base
