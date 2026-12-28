---
title: Admit only the same rule programs
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-04hxvy
  - mara-dnjcjs
created_at: 2026-12-28T16:34:11Z
---

Port the lexer, grammar, include handling, typed declarations, name resolution and plan validation with the shared graph pass. Preserve the exact admission profile, depth and expansion limits.

Mara items: ADR-PROGRAM-PROFILE, REQ-PROGRAMS-ONLY-COMPUTE, REQ-PROGRAM-FAULTS-REPORTED, REQ-PROJECT-AUTHORED-LOGIC.

Check in disposable projects. Run every internal admission case and the recorded probes including the bounded stack check. Compare the selected source location, reason and ordering on refusals. Feed admitted programs through the existing fixtures. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
