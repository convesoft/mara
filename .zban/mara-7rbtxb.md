---
title: Plan cross-document moves, ID renames and project repairs
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-t93fxs
created_at: 2026-12-28T16:34:12Z
---

Port move, rename, repair and relinking. Keep reference destinations, code markers, footnote ownership and the prescribed per-file order. Refuse ambiguous, destructive or unreadable plans.

Mara items: REQ-MOVE-ITEM, REQ-RENAME-ID, REQ-ONE-FIX-OPERATION, ADR-LINK-DESTINATION-SPELLING, ADR-MENTIONS-BEFORE-ID-ROW, REQ-INTERRUPTED-EDIT-LOSES-NOTHING.

Check in disposable projects. Run all relink and fix cases plus in-memory checks of plan boundaries, survivor order and bad splices. Verify emitted plans against interrupted-edit states and retry behavior. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
