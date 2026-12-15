---
title: Reject early item boundaries and prevent duplicate text on update retries
status: done
type: bug
parent: mara-qzp1gd
discovered_from: mara-sjjsnm
created_at: 2026-12-15T18:29:03Z
closed_at: 2026-12-15T19:42:24Z
---

At `2ebb9b6`, `item create` and `item update` accept `A.\n\n---` as a body, but the item ends after `A.`. Each repeated update adds another separator. The same happens with a break followed only by a link definition. A break followed by narrative already fails. This reaches the guard defect from mara-w8gafr through public operations.

- [x] Refuse an inserted item or body update that ends its own item early with a top-level thematic break, including a final break or one before trailing definitions. Keep refusing extra narrative, items and MID anchors. Use parsed boundaries to distinguish code examples, setext underlines and nested breaks inside a final list or quote.
- [x] Accept trailing link definitions and whitespace beyond the last block. Retry `[x][r].\n\n[r]: /foo` and `A.` followed by three spaces. Identical updates currently accumulate definitions or spaces outside the item and must stop doing so.
- [x] Preserve pre-existing page definitions, formatting and separators without treating them as item text. Moving an item that uses external definitions remains separate in mara-j30pfj.
- [x] Test direct read-back of inserted text and real CLI and MCP create and update at EOF and before another item, including CRLF. Unsafe edits report `unreadable-edit` before the first write and leave all files byte-identical.
- [x] Check one parse per distinct content, work counters and near-linear scaling. Align the `Expect::Item` and `ReadBack::edit` comments and the authoring guidance with the guard’s treatment of trailing definitions and spaces.

See ADR-READ-BACK-EVERY-EDIT, REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING and REQ-CLI-MCP-PARITY.

## Summary of Changes

- Reproduced early endings and accumulating definitions and spaces in a disposable project. Guarded inserted and updated bodies with the parsed region boundary and preserved the parser's missing-separator diagnostic.
- Verified direct read-back and CLI and stdio MCP parity at EOF and before another item with LF and CRLF. Refusals leave all files unchanged. Identical retries report no changed files and count only the original parse.
- Passed project and schema validation, enforcement checks, zban check, fast checks and full checks, including all 36 selected work and scaling tests.

## Decisions made

- Record the region end separately from the last block so page definitions and spacing stay outside the replacement span. A top-level thematic break ends the region even when it produces no following block.
- Compare complete supplied lines within that region on retry. Do not treat part of a multiline link definition as a complete match, even when an earlier definition shadows it. A later body replacement preserves bytes beyond the last block. The policy on moving external definitions stays unchanged.

- Require a replacement body to contain a Markdown block even when the original item already lacks one. Otherwise, each retry can add another link definition while leaving the body empty.
