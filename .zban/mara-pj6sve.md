---
title: Allow updates and repairs that preserve a shared footnote
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
blocked_by:
  - mara-7nfqsg
discovered_from: mara-sjjsnm
created_at: 2026-12-15T18:28:53Z
---

At `2ebb9b6`, start a lean page with `Page[^n].`, a blank line, a separator and GOAL-GUIDE. End its body with the following Markdown.

~~~markdown
Details.

[^n]: Shared page note.
~~~

`item update` refuses even the identical body with `unreadable-edit`. Removing only the item’s anchor makes `project fix` refuse to restore it. The writer treats a definition that starts within the replacement as a different target even when it survives intact.

- [ ] Accept an identical body, prose-only changes and harmless spacing after the label when the same first matching definition survives. Cover references in narrative and in the item title. Preserve successful renames of links inside a definition.
- [ ] Restore the missing anchor. Also repair a stale reference link with an unrelated footnote between the link and its definition. Preserve unrelated source and verify that a second fix changes nothing. Coordinate link repairs with mara-j30pfj.
- [ ] Reject changes of meaning, deletion and shadowing, including an earlier definition inserted elsewhere. Matching labels or trimmed text alone cannot establish identity. Cover nested Markdown, meaningful whitespace, multiline bodies and Unicode labels.
- [ ] Exercise the engine and real CLI and MCP projects. Unsafe edits must explain the conflict with `unreadable-edit` before the first write and leave every file byte-identical.
- [ ] Reuse the checked parse and avoid repeated comparisons for many references to the same definition. Check work counters and near-linear scaling, document the rule and verify enforcement.

See ADR-READ-BACK-EVERY-EDIT, REQ-UPDATE-ITEM, REQ-ONE-FIX-OPERATION, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-CLI-MCP-PARITY and REQ-NEAR-LINEAR-SCALING.
