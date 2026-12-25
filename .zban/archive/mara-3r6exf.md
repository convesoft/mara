---
title: Remove the mechanical junk from the daemon tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:18:35Z
closed_at: 2026-12-25T16:26:13Z
---

An audit of the repository at `11355cbd` found 20 small leftovers of coding agents in 10 files of `crates/mara/tests/daemon`: comments that repeat the code, wrong comments, needless clones and collections, a field that duplicates one of `Child`, and methods more public than their callers need.

Outcome: these are gone, and the daemon tests check exactly what they checked before.

- [x] Apply each finding that the code confirms
- [x] The same tests run and pass before and after, and no `@mara` marker is lost

Out of scope:

- The second Linux `cfg` in `caller.rs` (finding mara-tests-13/f3). Findings about impossible cases belong to a separate pass over guards.
- The weak assertion of `a_server_serves_in_process_until_a_daemon_runs_and_then_through_it` in `mcp.rs` (audit bug mara-tests-15/b5). The test can pass when no daemon serves a follow-up read. This issue keeps it as it is.

## Summary of Changes

19 of the 20 findings are applied in 9 files. The daemon tests lose 17 lines net. No Mara item changes.

Proof, on Linux against the base `10968159`:

- `pnpm run checks:fast` passed before and after. Both results hold the same 1,066 nextest and 234 Vitest cases by name, all passed. The second run took the 225 cases of the unchanged engine crate from the Nx cache and ran the 779 of `mara` afresh.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,261 tests on both sides. No `@mara` marker was lost or moved.

`caller.rs` is unchanged, because its only finding is the one out of scope.

Ruled out: a separate handle for the MCP server's stdin in `mcp.rs`. `Child::wait_with_output` closes the pipe before it waits, as the removed line did.
