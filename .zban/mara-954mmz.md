---
title: Reject early item boundaries and prevent duplicate text on update retries
status: in-progress
type: bug
parent: mara-qzp1gd
discovered_from: mara-sjjsnm
created_at: 2026-12-15T18:29:03Z
---

At `2ebb9b6`, `item create` and `item update` accept `A.\n\n---` as a body, but the item ends after `A.`. Each repeated update adds another separator. The same happens with a break followed only by a link definition. A break followed by narrative already fails. This reaches the guard defect from mara-w8gafr through public operations.

- [ ] Refuse an inserted item or body update that ends its own item early with a top-level thematic break, including a final break or one before trailing definitions. Keep refusing extra narrative, items and MID anchors. Use parsed boundaries to distinguish code examples, setext underlines and nested breaks inside a final list or quote.
- [ ] Accept trailing link definitions and whitespace beyond the last block. Retry `[x][r].\n\n[r]: /foo` and `A.` followed by three spaces. Identical updates currently accumulate definitions or spaces outside the item and must stop doing so.
- [ ] Preserve pre-existing page definitions, formatting and separators without treating them as item text. Moving an item that uses external definitions remains separate in mara-j30pfj.
- [ ] Test direct read-back of inserted text and real CLI and MCP create and update at EOF and before another item, including CRLF. Unsafe edits report `unreadable-edit` before the first write and leave all files byte-identical.
- [ ] Check one parse per distinct content, work counters and near-linear scaling. Align the `Expect::Item` and `ReadBack::edit` comments and the authoring guidance with the guard’s treatment of trailing definitions and spaces.

See ADR-READ-BACK-EVERY-EDIT, REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING and REQ-CLI-MCP-PARITY.
