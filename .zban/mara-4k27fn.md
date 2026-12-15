---
title: Prevent create and move from splitting a draft that lacks only its MID anchor
status: in-progress
type: bug
priority: high
discovered_from: mara-1tx322
created_at: 2026-12-15T17:38:20Z
---

At fb32fda, start a lean project with this document at docs/a.mara.md. Validation reports incomplete-item and project fix can supply the anchor.

```markdown
## One

| Type | Goal |
| --- | --- |
| ID | GOAL-ONE |
| Status | Draft |

Details.
```

Before running fix, create a goal with --line 3 or move one here from a second document with --line 3. Both commands insert between the heading and the table. The bytes remain but project fix now reports no repairs, validation passes and get GOAL-ONE fails with unknown-item. The parser tracks this draft in Document::anchorless, separately from complete items.

- [ ] Protect the interior of a repairable draft in both operations. Keep insertion before the heading valid.
- [ ] Check that refusal preserves all files and that project fix still recovers the draft. Cover CLI and MCP.

See REQ-CREATE-ITEM, REQ-MOVE-ITEM, REQ-MINIMAL-REWRITE and REQ-ONE-FIX-OPERATION.
