---
title: Hold the repeated test code of mara-in-process once
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:24:36Z
---

The library tests in `crates/mara-in-process/tests/library` hold each repeated piece of test code once and test exactly what they test today.

An audit found five duplicates in `inputs.rs`, `write.rs` and `project.rs`. No production code, assertion or Mara item changes.

- [ ] Share the temporary project fixture of `inputs.rs` and `write.rs` (small-crates-01/f1, clones-01/f11)
- [ ] Create the FIFOs of the `.gitignore` test through one helper (small-crates-01/f7)
- [ ] Collect the path and code of each diagnostic through one helper (clones-04/f3)
- [ ] Let `tempfile` create and remove the directories of `project.rs` (small-crates-02/f1)
- [ ] Show that the same tests run and that no test, check or marker is lost
