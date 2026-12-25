---
title: Remove comment noise, wrappers and wordy idioms from the engine's read, relink, snapshot, validation and write modules
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:18:19Z
---

The slop audit at `11355cbd` found comments that repeat or contradict the code, wrappers that do nothing and wordy idioms in `crates/mara-engine/src`. This issue covers `read`, `relink`, `scan`, `schema`, `snapshot`, `validation`, `work` and `write`, with the signature of `Object::array` in `json.rs` that two findings need. mara-6wnjd1 covers the other modules. The engine behaves exactly as before.

- [ ] Apply the mechanical findings of these modules
- [ ] Show that no test, check or marker is lost

Out of scope: guards that the audit calls impossible cases, clones that `clippy::redundant_clone` will find, and the reported bugs in these files, whose behavior stays as it is.
