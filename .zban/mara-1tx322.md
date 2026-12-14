---
title: Define insertion at the first anchor consistently for create and move
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-8vqk4a
created_at: 2026-11-16T11:09:50Z
---

Found while writing the MCP parity tests (mara-8vqk4a); the behaviour is the same through the CLI.

A page created by `item create` can start at line 1 with an anchor. Create rejects that line as `invalid-position`. Move excludes the exact start from its interior check. Reproduce both via CLI and MCP before deciding which positions to allow (`docs/authoring/index.mara.md#single-file-write-requests-and-results` and `docs/authoring/index.mara.md#move-and-rename-edits`).

Who meets it: an author or agent who wants to put an item first in a document that holds only items. Workaround: write a heading or a sentence at the top first.

- [ ] Decide whether the line of a region's first block (anchor, or `---` before it) places an item before that region, and write it into `docs/authoring/index.mara.md#single-file-write-requests-and-results` and `docs/authoring/index.mara.md#move-and-rename-edits`
- [ ] If so, accept it in `item create` and `item move`, with cases in the create and move suites

See REQ-CREATE-ITEM, REQ-MOVE-ITEM.
