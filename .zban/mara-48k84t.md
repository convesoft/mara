---
title: Clean thirteen small areas of the mara tests
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:25:04Z
---

## Goal

The authoring, convert, facts, fix, init, mcp, prime, programs, reads, relink, results, support and validation areas of `crates/mara/tests` carry no comment that repeats the code, no dead code, no wrapper that does nothing and no wordy idiom. They test exactly what they test today.

## Context

A full audit at commit `11355cbd` found 82 mechanical findings in 45 files of these areas. No production code and no Mara item changes. Files under `crates/mara/tests/code/` belong to pull request 328 and stay as they are.

## Tasks

- [ ] Apply the confirmed findings, or record why one is skipped
- [ ] Show that no test, marker or assertion was lost
