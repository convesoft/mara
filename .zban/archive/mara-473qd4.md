---
title: Prevent edits from erasing content after an ambiguous HTML block ending
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-zq6awt
created_at: 2026-12-16T05:16:52Z
closed_at: 2026-12-16T06:33:25Z
---

Protect the next item, narrative and inbound links when the Markdown parser misses an HTML block ending.

## Reproduce at 8a5880c

Create GOAL-GUIDE followed by GOAL-OTHER in a lean document. Replace the first body by hand with these lines.

```html
<pre>
Example.
</PRE>
```

Validation reports `html-end-tag-case`. Try each operation on a fresh copy. Updating the first body or deleting GOAL-GUIDE erases GOAL-OTHER. The resulting file passes validation. Moving GOAL-GUIDE takes both items.

A different end tag also hides text. Put these lines in the first body. Leave a blank line on each side of the thematic break.

```markdown
<script>
let name = "</pre>";

/*

---

Unrelated narrative.
*/
</script>
```

Validation passes. Updating or deleting the item loses the narrative. In a separate document, replace the break and narrative with a link to GOAL-GUIDE by MID. Delete succeeds despite the link. Move and rename can leave it stale.

## Decisions made

Under delegated technical review, make local edit safety a release blocker. The independent Neon High review confirmed that a parsed body can already include the next region. Reading back only the proposed bytes cannot recover the lost boundary. Refuse an unsafe edit before writing any file.

Keep the existing `html-end-tag-case` diagnostic. Identify a different closing tag when it ends the block earlier than the parser recognizes. A matching lowercase end tag on the same line makes the boundary unambiguous. Leave the dependency upgrade and external report in mara-zq6awt.

- Use `html-end-tag-mismatch` for the first different raw closing tag. For new text, point to the line in the proposed document so the author can correct that tag.
- Check stored parser diagnostics across all documents before delete, move or rename. A hidden reference can use a definition outside the block. Check only the replaced body and newly written text for create and update.
- Bump the parser cache version from 16 to 17. Keep the parser dependency unchanged.

## Acceptance for 0.4.0

- [x] Refuse a body replacement if the edited item can hide another region. Prevent create and update from introducing an ambiguous block. Keep title and field edits that preserve the body and allow body changes to unaffected items.
- [x] Refuse delete, move and rename when an ambiguous block in any document can hide an inbound link or a region. Include indirect reference links whose definitions lie outside the block.
- [x] Return `unreadable-edit` with the offending path, line and a way to correct the ending. Check every project file for byte equality after refusal.
- [x] Compare CLI and MCP results for script, pre, style and textarea. Cover mixed case, a different closing tag, a later matching end tag, lists, quotes, LF, CRLF and CR.
- [x] Keep ordinary lowercase endings, uppercase opening tags and same-line endings working. Exclude examples in code and comments. Unrelated diagnostics must still allow safe edits. With normal inbound links, move and rename update links and delete reports `targeted-item`.
- [x] Document the policy, update the parser cache version and verify work counters and the 2.3× CPU limit per doubling.

See REQ-SOURCE-IS-PUBLISHED-FORM, REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-DELETE-ITEM, REQ-MOVE-ITEM, REQ-RENAME-ID, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, ADR-READ-BACK-EVERY-EDIT, REQ-CLI-MCP-PARITY, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.

## Summary of Changes

Mara now refuses unsafe edits before any file changes. ADR-READ-BACK-EVERY-EDIT records the policy. Tests compare CLI and MCP responses and the entire project tree after each refusal, then reload safe edits.

Reproduced both losses on 0788b8e. On Linux omair, project fix, schema and project validation, enforcement map and links, zban check, checks:fast and the exclusive full checks passed. All 41 release tests passed, including the 2.3× CPU limit per doubling for the hidden reference case. Refusal parsed just the two input documents at every size.
