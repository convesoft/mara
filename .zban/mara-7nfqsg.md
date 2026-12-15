---
title: Preserve the first footnote target across Unicode case differences
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-sjjsnm
created_at: 2026-12-15T18:28:38Z
---

At `2ebb9b6`, put `[^straße]: First.` in the narrative before the separator and GOAL-GUIDE in `docs/a.mara.md`. Give the item the body `Notes[^STRASSE].` and put `[^straße]: Second.` in `docs/b.mara.md`. Both pages validate before and after `item move GOAL-GUIDE docs/b.mara.md`, but the note silently switches to the second definition. Each file has only one definition. With `strasse` in both definitions, Mara refuses the move.

Mara lowercases labels when recording definitions. The parser uses Unicode case folding. `pulldown-cmark` already brings `unicase` into `Cargo.lock`.

- [ ] Record the first matching definition using the parser’s label equivalence. Preserve stored labels and source bytes. Cover ASCII, `straße` and `STRASSE`, and `σ` and `ς`.
- [ ] Add regression tests that fail before the fix. In real CLI and MCP projects, refuse a move that leaves the definition behind even when the destination resolves the same reference. Keep moves with internal definitions working.
- [ ] Test create, update and delete with references inside and outside edited spans. Reject a new item binding to an outside definition, a changed target for untouched text, and deletion or shadowing of its first match. For `[^SS]`, adding a later `[^ss]` after `[^ß]` must succeed and leave the first match in place.
- [ ] Report `unreadable-edit` before the first write on unsafe edits. Verify every project file stays byte-identical.
- [ ] Review `PARSER_VERSION` and dependent cursors. Keep one parse per distinct content and check work counters and near-linear scaling. Document the matching and safety rule and verify enforcement.

See ADR-READ-BACK-EVERY-EDIT, REQ-MOVE-ITEM, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-CLI-MCP-PARITY and REQ-NEAR-LINEAR-SCALING.
