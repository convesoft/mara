---
title: Collect a fresh project input generation on Linux
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:33:02Z
---

Port project discovery, raw path support, directory and bounded file reads, ignore and symlink handling, precise per-file identity and native stamp settlement. Reuse compatible std.sys facilities. Preserve unreadable input diagnostics.

Mara items: REQ-ONE-PROJECT-PER-OPERATION, REQ-NEVER-STALE, REQ-READS-NEVER-WRITE, ADR-GITIGNORE-FILTERS-INPUTS, REQ-WORK-FOLLOWS-CHANGE.

Check in disposable projects. Compare nested projects, bad encodings, symlinks, permissions, oversized files, disappearing inputs, ignore changes and the native two-second window. Check no mutation from reads and stable work counts. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
