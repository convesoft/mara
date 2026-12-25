---
title: Make the weak unit tests of the mara crate fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:09:23Z
closed_at: 2026-12-25T21:23:29Z
---

## Goal

Each of the 8 weak unit tests that the audit found in `crates/mara/src` fails when the behavior it names breaks, and passes when only the internals change.

Mara items whose tests change: REQ-PROGRAMS-ONLY-COMPUTE, ADR-SOUFFLE-SANDBOX. No item changes.

## Context

Audit unit `strengthen:mara-src`: 8 findings in the test modules of `daemon.rs`, `session.rs`, `system/memory.rs` and `rules/sandbox/tests.rs`. Only tests change. No timeout, deadline or poll interval changes, and no sandbox test becomes less strict.

- [x] Each finding is confirmed in the code, and its test asserts the missed behavior
- [x] For each finding, a change to the product passes the old test and fails the new one
- [x] For each change detector, a rewrite of the internals that keeps the behavior fails the old test and passes the new one
- [x] Each strengthened test passes ten times in a row
- [x] The crate runs the same tests by name as before

## Summary of Changes

All 8 findings are applied. Only test code changes. No test name, `@mara` marker, timeout or deadline changes.

Each product change below was made alone, and both versions of the test ran under it, on Linux on arm64. On unchanged code both pass.

| Finding | Product change | Old test | New test |
| --- | --- | --- | --- |
| `13/f1` | `read_frame` does not check the length | passes | fails in `frames_carry_their_payload_and_end_cleanly` |
| `20/f2` | the child exits with status 1 before `exec` | passes | fails in the five `the_child_cannot_*` tests and `the_child_holds_no_inherited_descriptor` |
| `20/f2` | the fault drops what Soufflé printed | passes | fails in those six and `the_provenance_run_is_sandboxed_alike` |
| `20/f4` | an evaluation returns no rows | fails | fails |
| `20/f4` | rewrite: `Debug` of `Value` prints the bare number | fails | passes |
| `20/f7` | descriptors are not marked close-on-exec, and the test opens the secret at 1100 | passes | fails |
| `21/f6` | an evicted evaluation stays readable | passes | fails in the two tests that evict evaluations |
| `21/f6` | the newest outcome is dropped first | fails | fails |
| `21/f6` | the same explained outcome is kept twice | fails | fails |
| `21/f6` | a repeated explained outcome is discarded with the one kept | passes | fails |
| `21/f6` | a kept compile error never counts against the budget | fails | fails |
| `21/f6` | rewrite: the queue holds the newest first, or gets an entry of no size for a repeated outcome | fails | passes |
| `21/f7` | the lookup ignores the Soufflé executable | passes | fails in `an_outcome_is_kept_for_the_souffle_that_gave_it` |
| `22/f6` | adding and removing an entry leaves the directory's time | passes | fails in `every_change_shows_in_a_stat` |
| `22/f7` | removing an entry leaves the directory's time | passes | fails in the same |
| `22/f7` | rewrite: the logical clock starts 2 s later | fails | passes |

The 16 tests passed ten times in a row. `pnpm run checks:fast` is the check for hand-in, against a base of 781 nextest cases of `mara`.

Ruled out:

- Requiring the helper's report in `stopped`. Real Soufflé goes through it too and prints its own message.
- Requiring that the secret's descriptor is below 1024. That fails on a correct product where the test process holds many files. The helper looks at the actual number instead.
- A new lookup function in `session.rs`. The tests call `Evaluated::evaluate` with a file that cannot run in Soufflé's place, so an outcome that is not kept shows as a fault of the host.
