---
title: Define insertion at the first anchor consistently for create and move
status: done
type: bug
discovered_from: mara-8vqk4a
created_at: 2026-11-16T11:09:50Z
closed_at: 2026-12-15T17:43:46Z
---

Found while writing the MCP parity tests (mara-8vqk4a); the behaviour is the same through the CLI.

A page created by `item create` can start at line 1 with an anchor. Create rejects that line as `invalid-position`. Move excludes the exact start from its interior check. Reproduce both via CLI and MCP before deciding which positions to allow (`docs/authoring/index.mara.md#single-file-write-requests-and-results` and `docs/authoring/index.mara.md#move-and-rename-edits`).

Who meets it: an author or agent who wants to put an item first in a document that holds only items. Workaround: write a heading or a sentence at the top first.

- [x] Decide whether the line of a region's first block (anchor, or `---` before it) places an item before that region, and write it into `docs/authoring/index.mara.md#single-file-write-requests-and-results` and `docs/authoring/index.mara.md#move-and-rename-edits`
- [x] If so, accept it in `item create` and `item move`, with cases in the create and move suites

See REQ-CREATE-ITEM, REQ-MOVE-ITEM.

## Summary of Changes

Create now checks the insertion byte against the item span, as move already did. The authoring guide and both requirements describe the boundary. Tests cover a first anchor created by Mara, an anchor after a separator, interior lines, mixed line endings, a repeated move and CLI/MCP parity.

Reproduced the difference on fb32fda through both hosts and verified that both operations now insert at line 1. Checked front matter, a byte order mark, LF, CRLF, CR and same-file moves. Project fix, schema and project validation, enforcement queries, zban check and both local check suites passed. The full suite passed on retry after an unrelated npm tarball test failed.

## Decisions made

- `--line N` inserts before line N. The line of an existing anchor and the separator before it are both valid positions. Reject positions strictly inside an item.
