---
title: Clean up comments, dead code and needless copies in the performance tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:48:29Z
closed_at: 2026-12-25T16:13:13Z
---

## Goal

The test code in `crates/mara/tests/performance/` carries no comment that is wrong or repeats the code, no dead code, no wrapper that does nothing and no needless copy. Every test still proves what it proved before, and every counter bound and growth limit stays as it is.

## Tasks

- [x] Correct the stale comments in `cli.rs`, `code_add.rs`, `lean.rs`, `mcp.rs` and `results.rs`, and drop the one in `work_counters.rs` that repeats the code
- [x] Remove the unused counter names of `assert_counts` and the `Warm::with_home` setter
- [x] Remove the needless copies and collections in `code_add.rs`, `code_get.rs`, `mcp.rs`, `restore.rs`, `warm.rs`, `warm_code.rs` and `work_counters.rs`
- [x] Compare the tests and contract links with the base, and run the full checks with the performance tests

## Out of scope

- The unreachable fallback in `check_cold` of `work_counters.rs`. Guard removals have their own pass.
- Known weaknesses of tests in the edited files, whose behavior stays as it is. In `lean.rs`, the generated report has no case for the tests in `mod other`. In `code_add.rs`, the checks that a pin moved accept any edit of the configuration, a changed usage layout can empty the list of operations, and `reports_fallback` accepts a result without diagnostics. In `code_get.rs`, the warm `get` test does not check that the daemon listed the code. In `warm.rs`, two read cases repeat the command before them. In `warm_code.rs`, the warm `get` test never creates the older record it should compete with.

## Summary of Changes

The performance test code is 22 lines shorter. Six comments now match the code and one that repeated it is gone. `assert_counts` lost two counter names that no caller used, and `Warm::with_home` is gone, because its only caller replaced one empty private `HOME` with another. The other edits borrow or move values that the code copied. No test, counter bound or growth limit changed.

Proof on commit 7fa1b390, against dd96849d:

- `pnpm run checks:fast` passes. It covers 1,066 nextest cases and 216 Vitest cases, as many as on the base.
- `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.
- `mara:test:performance` passes with 49 tests. It was not run on the base.
- `verification-changes` and `test-changes` each return only the `complete` row, with 1,252 tests on both sides. No `@mara` marker was lost.

Ruled out:

- Adding report cases for the tests in `mod other` of `lean.rs`. That changes the measured workload, so only the comment was corrected.
- Passing the arguments of `code update` as a literal in the call. `rustfmt` splits the call over six lines, so the array keeps its name and only the copy is gone.
