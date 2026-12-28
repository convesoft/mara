---
title: Invalidate project caches on the same filesystem events
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-4tzzhg
created_at: 2026-12-28T16:35:09Z
---

Port Linux tracking and watcher lifecycle, including generation checks, invalidation of pending reads, missed events, root replacement and ignored files. Keep directory metadata, program text and pin changes visible.

Mara items: REQ-NEVER-STALE, REQ-WORK-FOLLOWS-CHANGE, ADR-MEMORY-ONLY-CACHES, ADR-CONTENT-KEYED-VALUES.

Check in disposable projects. Compare all event sequences, force rescan through the original test controls and measure unchanged, one-file and full refresh work. Confirm no stale result can replace a newer snapshot. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
