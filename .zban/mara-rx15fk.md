---
title: Serve concurrent operations from a consistent in-memory generation
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-fkc7jw
  - mara-k9aje2
  - mara-e3swe7
  - mara-fqebca
created_at: 2026-12-28T16:35:09Z
---

Port the project and session engine, grammar reuse, generation ownership, concurrent reads, bounded caches, cancellation and repeated work through the actual adapters.

Mara items: REQ-READS-DURING-VALIDATION, REQ-NEVER-STALE, REQ-WORK-FOLLOWS-CHANGE, ADR-MEMORY-ONLY-CACHES, ADR-CONTENT-KEYED-VALUES.

Check in disposable projects. Run engine and in-process generation tests against Blood, including overtaken reads, dirty inputs, shared loads, changing programs, memory bounds, post-failure recovery and work counters. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
