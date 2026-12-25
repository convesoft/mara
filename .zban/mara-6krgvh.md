---
title: Clean up comments, dead code and needless copies in the performance tests
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:48:29Z
---

## Goal

The test code in `crates/mara/tests/performance/` carries no comment that is wrong or repeats the code, no dead code, no wrapper that does nothing and no needless copy. Every test still proves what it proved before, and every counter bound and growth limit stays as it is.

## Tasks

- [ ] Correct the stale comments in `cli.rs`, `code_add.rs`, `lean.rs`, `mcp.rs` and `results.rs`, and drop the one in `work_counters.rs` that repeats the code
- [ ] Remove the unused counter names of `assert_counts` and the `Warm::with_home` setter
- [ ] Remove the needless copies and collections in `code_add.rs`, `code_get.rs`, `mcp.rs`, `restore.rs`, `warm.rs`, `warm_code.rs` and `work_counters.rs`
- [ ] Compare the tests and contract links with the base, and run the full checks with the performance tests

## Out of scope

- The unreachable fallback in `check_cold` of `work_counters.rs`. Guard removals have their own pass.
- Known weaknesses of tests in the edited files, whose behavior stays as it is. In `lean.rs`, the generated report has no case for the tests in `mod other`. In `code_add.rs`, the checks that a pin moved accept any edit of the configuration, a changed usage layout can empty the list of operations, and `reports_fallback` accepts a result without diagnostics. In `code_get.rs`, the warm `get` test does not check that the daemon listed the code. In `warm.rs`, two read cases repeat the command before them. In `warm_code.rs`, the warm `get` test never creates the older record it should compete with.
