---
title: Remove guards for impossible states from the tests of mara
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:59:52Z
closed_at: 2026-12-26T11:04:13Z
---

An audit of the repository at `11355cbd` found six checks in `crates/mara/tests` that guard a state that cannot occur. A quiet fallback there can hide a wrong state from the test.

Outcome: each guard whose state cannot occur today is gone, so that a wrong state fails the test.

- [x] Remove each guard whose state is ruled out by a type or by its only writer
- [x] The same tests run and pass before and after, and no `@mara` marker is lost

One finding no longer holds, because `main` moved after the audit. Its code stays:

- `Paused::child` in `fix.rs` (mara-tests-18/f8). #412 added a `Drop` that reads the `None` that `finish` leaves.

## Summary of Changes

Five of the six guards are gone. No Mara item and no product code changes.

- `no_temporary_file` in `authoring/main.rs`: `str::rsplit` always yields a segment, so the fallback becomes `expect`.
- The ACL test in `daemon/caller.rs`: `#![cfg(target_os = "linux")]` in `daemon/main.rs` covers the whole suite, so the second `cfg` goes.
- `check_cold` in `performance/work_counters.rs`: the same `Reads::Writes` value sets `written` a few lines above, so the zero becomes `expect`.
- `capitalize` in `support/corpus.rs`: it is private, and its four callers pass at least one word of `WORDS`, so the empty string becomes `expect`.
- `mcp_request` in `support/requests.rs`: none of its callers passes `--key=value`, so that branch goes. Such an option now fails the test. The performance suite writes `results read` that way, but only for the CLI, because `results read` is no MCP tool.

Proof, on Linux arm64 against the base `50f1dafc`:

- `pnpm run checks:fast` passed before and after with the same 1,095 nextest and 253 Vitest cases by name.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,299 tests on both sides. No `@mara` marker was lost or moved.
- In the release performance suite all 11 `work_counters` tests passed. `scaling::per_row_growth_per_doubling` and `results::results_read_growth_per_doubling` failed. Both also fail on the base, where two full runs failed 2 of 2 and 1 of 2. Run alone, the first passed 10 of 10 times with the change and 5 of 5 on the base. mara-swz4jr tracks it.

One earlier `checks:fast` on the untouched base failed in `postgres::pgtap_assertions_and_test_functions_are_tests_that_own_their_markers`, which found no rows. It then passed three times alone and in both later full runs. The cause is unknown.
