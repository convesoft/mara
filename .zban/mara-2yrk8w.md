---
title: Prove that interrupted edits preserve external changes after retry
status: in-progress
type: task
priority: high
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
---

An editor can save a file after Mara has replaced another file. In crates/mara/tests/relink/interrupted.rs the test checks those bytes at the stop, but skips the final comparison on a changed-file move. A rename retry checks only diagnostics.

Mara items are REQ-INTERRUPTED-EDIT-LOSES-NOTHING and REQ-MINIMAL-REWRITE. See the write procedure in docs/authoring/writes.mara.md and apply in crates/mara/src/write.rs.

- [ ] Extend the existing interruption cases for a move and a rename. Retry while the operation can still finish. Reopen the project and compare the files with an uninterrupted result that includes the independent edit exactly once. Check permissions, unique identity and repaired links.
- [ ] Exercise an I/O failure when flushing the directory after a successful rename. Confirm the diagnostic names the replaced files, the files on disk agree, and the documented recovery succeeds.
- [ ] Show the assertions catch a lost edit or an omitted replacement. Keep the existing interruption matrix.
