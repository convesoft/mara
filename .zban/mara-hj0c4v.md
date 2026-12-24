---
title: Link the tests that prove writer locking and interrupted moves
status: in-progress
type: task
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
---

The audit ran three safety tests that Mara reported with zero linked contracts. Give maintainers a way to find these assertions from the contracts and writer code.

Mara items are REQ-WRITERS-SERIALIZED and REQ-INTERRUPTED-EDIT-LOSES-NOTHING.

- [ ] Link the lock and preservation assertions in crates/mara/tests/mcp/writers.rs and crates/mara/tests/relink/safety.rs to REQ-WRITERS-SERIALIZED.
- [ ] Link the interrupted move and duplicate diagnostic in crates/mara/tests/daemon/writes.rs to REQ-INTERRUPTED-EDIT-LOSES-NOTHING.
- [ ] Confirm the three tests run and each appears under the intended contract in test-results. Check affected-tests from crates/mara/src/write.rs. Leave the existing assertions and other links intact.
