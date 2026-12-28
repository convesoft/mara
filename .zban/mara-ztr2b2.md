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
  - mara-d1mmj9
created_at: 2026-12-28T16:34:11Z
---

Port the lexer, grammar, include handling, typed declarations, name resolution and plan validation with the shared graph pass. Preserve the exact admission profile, depth and expansion limits.

Mara items: ADR-PROGRAM-PROFILE, REQ-PROGRAMS-ONLY-COMPUTE, REQ-PROGRAM-FAULTS-REPORTED, REQ-PROJECT-AUTHORED-LOGIC.

Check in disposable projects. Run every internal admission case and the recorded probes including the bounded stack check. Compare the selected source location, reason and ordering on refusals. Feed admitted programs through the existing fixtures. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use the syntax tree and locations from mara-d1mmj9. Resolve and admit the resulting program, check recursion and expansion and keep all 31 assigned contract tests on the complete admission path, including the 1 MiB stack case. A successful parse alone must never authorize evaluation.

- [ ] Verify that admission works on the syntax tree of mara-d1mmj9. Moved here from that issue, because no admission code existed when the parser landed.
