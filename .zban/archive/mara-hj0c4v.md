---
title: Link the tests that prove writer locking and interrupted moves
status: done
type: task
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
closed_at: 2026-12-24T21:19:43Z
---

The audit ran three safety tests that Mara reported with zero linked contracts. Give maintainers a way to find these assertions from the contracts and writer code.

Mara items are REQ-WRITERS-SERIALIZED and REQ-INTERRUPTED-EDIT-LOSES-NOTHING.

- [x] Link the lock and preservation assertions in crates/mara/tests/mcp/writers.rs and crates/mara/tests/relink/safety.rs to REQ-WRITERS-SERIALIZED.
- [x] Link the interrupted move and duplicate diagnostic in crates/mara/tests/daemon/writes.rs to REQ-INTERRUPTED-EDIT-LOSES-NOTHING.
- [x] Confirm the three tests run and each appears under the intended contract in test-results. Check affected-tests from crates/mara/src/write.rs. Leave the existing assertions and other links intact.

## Summary of Changes

Added one `@mara verifies` marker above each of three existing tests. No assertion or existing link changed.

- `an_mcp_write_waits_for_the_write_lock` in crates/mara/tests/mcp/writers.rs verifies REQ-WRITERS-SERIALIZED.
- `a_rename_waits_for_the_lock_and_applies_to_the_changed_file` in crates/mara/tests/relink/safety.rs verifies REQ-WRITERS-SERIALIZED.
- `a_move_whose_daemon_is_killed_at_its_second_file_is_left_interrupted_and_reported` in crates/mara/tests/daemon/writes.rs verifies REQ-INTERRUPTED-EDIT-LOSES-NOTHING.

Checks:

- `pnpm run checks:fast` exited 0. All 777 selected tests of the `mara` crate passed.
- The `test-results` view, given that run's JUnit report for `mara`, shows each of the three tests as `pass` under its intended contract.
- The `affected-tests` view for crates/mara/src/write.rs lists all three files under those contracts. Before this change it could reach relink/safety.rs only through REQ-REFUSED-EDIT-CHANGES-NOTHING, and did not list daemon/writes.rs.
- `verification-changes` and `test-changes` against 25b0abd are complete and report no loss.
