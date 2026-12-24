---
title: Prove that interrupted edits preserve external changes after retry
status: done
type: task
priority: high
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
closed_at: 2026-12-24T21:18:29Z
---

An editor can save a file after Mara has replaced another file. In crates/mara/tests/relink/interrupted.rs the test checks those bytes at the stop, but skips the final comparison on a changed-file move. A rename retry checks only diagnostics.

Mara items are REQ-INTERRUPTED-EDIT-LOSES-NOTHING and REQ-MINIMAL-REWRITE. See the write procedure in docs/authoring/writes.mara.md and apply in crates/mara/src/write.rs.

- [x] Extend the existing interruption cases for a move and a rename. Retry while the operation can still finish. Reopen the project and compare the files with an uninterrupted result that includes the independent edit exactly once. Check permissions, unique identity and repaired links.
- [x] Exercise an I/O failure when flushing the directory after a successful rename. Confirm the diagnostic names the replaced files, the files on disk agree, and the documented recovery succeeds.
- [x] Show the assertions catch a lost edit or an omitted replacement. Keep the existing interruption matrix.

## Summary of Changes

crates/mara/tests/relink/interrupted.rs now recovers every interrupted move and rename as docs/authoring/writes.mara.md documents. It compares the result with an uninterrupted run on a project that already holds the other program's change. Each case checks file bytes, that change exactly once, permissions, unique MID anchors, the item's path and ID, and a clean `mara project validate`. Both tests verify REQ-INTERRUPTED-EDIT-LOSES-NOTHING and REQ-MINIMAL-REWRITE. Production code is unchanged.

The matrix keeps its four stops and gains a fifth, a failed directory flush after a successful rename. The test makes the directory write-only at the pause, so the rename succeeds and opening the directory for the flush fails with EACCES. The diagnostic lists the replaced files, the files on disk agree, and the documented recovery succeeds. An error from `fsync` itself is not provoked. It takes the same error path in `apply`.

Temporary faults in crates/mara/src/write.rs, each in a normal source build and then reverted, gave these results.

| Fault | Test before | Test now |
| --- | --- | --- |
| A retry drops the other program's change | passed | failed |
| A retry doubles that change | passed | failed |
| A retry omits its last replacement | failed in validation | failed on file contents |
| Permissions are not preserved | passed | failed |
| A failed directory flush is ignored | passed | failed |
| The replaced file is missing from the diagnostic | passed | failed |

Proof: `pnpm run checks:fast` passes on the committed tree.
