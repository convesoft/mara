---
title: Remove comment noise, dead code and wordy idioms from the engine's authoring, code, document, rules and program modules
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:01:21Z
---

The slop audit at `11355cbd` found comments that repeat or contradict the code, dead code, wrappers that do nothing and wordy idioms in `crates/mara-engine/src`. This issue covers `authoring`, `code`, `config`, `diagnostic`, `document`, `evaluation`, `facts`, `fix`, `pattern` and `program`. A second issue covers the other modules. The engine behaves exactly as before.

- [ ] Apply the mechanical findings of these modules
- [ ] Show that no test, check or marker is lost

Out of scope: guards that the audit calls impossible cases, clones that `clippy::redundant_clone` will find, and the reported bugs in these files, whose behavior stays as it is.
