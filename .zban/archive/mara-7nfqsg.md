---
title: Preserve the first footnote target across Unicode case differences
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-sjjsnm
created_at: 2026-12-15T18:28:38Z
closed_at: 2026-12-15T18:55:55Z
---

At `2ebb9b6`, put `[^straße]: First.` in the narrative before the separator and GOAL-GUIDE in `docs/a.mara.md`. Give the item the body `Notes[^STRASSE].` and put `[^straße]: Second.` in `docs/b.mara.md`. Both pages validate before and after `item move GOAL-GUIDE docs/b.mara.md`, but the note silently switches to the second definition. Each file has only one definition. With `strasse` in both definitions, Mara refuses the move.

Mara lowercases labels when recording definitions. The parser uses Unicode case folding. `pulldown-cmark` already brings `unicase` into `Cargo.lock`.

- [x] Record the first matching definition using the parser’s label equivalence. Preserve stored labels and source bytes. Cover ASCII, `straße` and `STRASSE`, and `σ` and `ς`.
- [x] Add regression tests that fail before the fix. In real CLI and MCP projects, refuse a move that leaves the definition behind even when the destination resolves the same reference. Keep moves with internal definitions working.
- [x] Test create, update and delete with references inside and outside edited spans. Reject a new item binding to an outside definition, a changed target for untouched text, and deletion or shadowing of its first match. For `[^SS]`, adding a later `[^ss]` after `[^ß]` must succeed and leave the first match in place.
- [x] Report `unreadable-edit` before the first write on unsafe edits. Verify every project file stays byte-identical.
- [x] Review `PARSER_VERSION` and dependent cursors. Keep one parse per distinct content and check work counters and near-linear scaling. Document the matching and safety rule and verify enforcement.

See ADR-READ-BACK-EVERY-EDIT, REQ-MOVE-ITEM, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-CLI-MCP-PARITY and REQ-NEAR-LINEAR-SCALING.

## Summary of Changes

Mara now records the first matching footnote definition even when Unicode case folding changes the length or spelling of a label. The CLI and stdio MCP tests compare every file on refusal and cover creation, moves, updates, deletion and shadowing. A later `[^ss]` leaves an earlier `[^ß]` in control of `[^SS]`.

The parser and both parity tests failed before the fix and passed afterward. Mara validation, the enforcement map and links, `zban check`, fast checks and full checks passed. All 34 selected performance tests passed on CPUs 0-7, including work counts and scaling with Unicode footnotes.

## Decisions made

- Use the same `unicase` keys as `pulldown-cmark` on the labels it emits. Keep the first definition span and preserve the source and reference spelling.
- Bump `PARSER_VERSION` to 13. The existing snapshot key includes the parser version. A cursor from version 12 returned `stale-cursor` for the same files, and a fresh cursor worked.
