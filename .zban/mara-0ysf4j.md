---
title: Validate project and item contents with Rust-equivalent diagnostics
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-k9aje2
  - mara-04hxvy
created_at: 2026-12-28T16:34:12Z
---

Validate typed attributes, relation targets, IDs, anchors, duplicates, cycles and global versus local diagnostics in the engine. Preserve line attribution, severity, unavailable checks and ordering.

Mara items: REQ-VALIDITY-COVERS-WHOLE-PROJECT, REQ-REPORT-EVERY-PROBLEM, REQ-INVALID-ROWS-REPORTED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-WORK-FOLLOWS-CHANGE.

Check in disposable projects. Compare all seeded invalid projects, item checks and schema diagnostics, reference cases and internal validation tests. Check repeated validation and doubling work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
