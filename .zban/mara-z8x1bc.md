---
title: Share the run and project fixtures of authoring, reads and relink
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:16:57Z
---

The authoring, reads and relink suites of `mara` each hold their own copy of the disposable project, and authoring and reads each hold their own copy of the finished-process record. Outcome: the three suites take them from one shared place and test exactly what they test today.

This is unit X01 of the cross-area merges. It follows ADR-TEST-SUPPORT-MODULES.

- [ ] `crates/mara/tests/support/project.rs` holds `Project` for the three suites
- [ ] `crates/mara/tests/support/run.rs` holds `Run` and `finish` for authoring and reads
- [ ] `mid` is one `format!` in authoring and in reads
- [ ] Each suite runs the same tests by name as before
- [ ] A broken step in each support file fails a named test
