---
title: Match the ordered file replacement procedure
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:33:02Z
---

Apply the ordered plan with the exact Rust locking, stale checks, path and permission handling, file and directory synchronization, rename, cleanup and interruption behavior. Retain the old hard link and copy permissions onto a replacement. Match the separate output-file rules.

Mara items: REQ-WRITERS-SERIALIZED, REQ-INTERRUPTED-EDIT-LOSES-NOTHING, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-OUTPUT-FILE, ADR-WRITE-MODEL, ADR-WRITE-PATHS-AS-USED.

Check in disposable projects. Follow verify-writes. Run dev verify writes with all four broken controls. Observe actual calls, inject failures at each boundary, test interruption and retry, hard links and untouched neighbors. Exercise writer races on real disposable files. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
