---
title: Make move and fix preserve link targets, titles and relation rows
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-m1r77q
  - mara-h8bc9x
  - mara-y9yz9c
  - mara-rhaycg
  - mara-jnvzxr
discovered_from: mara-esxqzv
created_at: 2026-11-15T15:39:30Z
---

The review of mara-esxqzv at `c69ab14` found a move bug in `crates/mara-engine/src/relink/links.rs:20`. The reviewer rated it exotic under the maintainer’s backlog rules of 2026-11-15. Given `[REQ-X](a.mara.md#MID "(a.mara.md#MID)")`, moving REQ-X to `c.mara.md` changed the title instead of the destination. The move succeeded but validation reported `stale-link-path`.

## Satisfied by mara-vtvpz3

PR #140 (`8a63505`) fixed the original case and the three checks from mara-y9yz9c.

- [x] Rewrite the actual destination on move and test a title that repeats it.
- [x] Rebase relative file and image paths, inline and in definitions inside the moved item, to preserve their targets.
- [x] Test a cross-directory move with a plain file link and an image.
- [x] Remove the file and image limitation from `docs/authoring/index.mara.md#move-and-rename-edits`.

## Decisions made

After the independent Neon High assessment at `20525c0` and CLI reproductions, the orchestrator split two release blockers from this backlog under delegated technical triage. The remaining backlog still requires the maintainer’s go-ahead before work starts.

- mara-p6kr7w owns false stale-path diagnostics and query loss in valid mentions and relations.
- mara-4xwfwg takes over the unresolved mara-rhaycg check for escapes, character references and repeated destinations in titles. Keep the unique literal rule for fix. A lookalike must never receive the edit.

## Deferred duplicate rows (mara-m1r77q)

The original engineering example used `Refines`. With today’s `Derives from`, put these rows on REQ-A in `docs/a.mara.md`, using the actual MID of REQ-B in `docs/b.mara.md`.

```markdown
| Derives from | REQ-B |
| Derives from | [REQ-OLD](old/b.mara.md#MID) |
```

- [ ] Test and document in `docs/authoring/index.mara.md#fix-repairs` that fix canonicalizes both values to `[REQ-B](b.mara.md#MID)`, keeps both rows and leaves `duplicate-row` visible for the author. Never silently delete metadata.

## Deferred move support (mara-h8bc9x)

Keep the `unreadable-edit` refusal from mara-jnvzxr for definitions outside the item, including immediately after its last block. Keep refusing moves that cannot safely locate a definition with backticks in its label or a nonbreaking space (NBSP) after the colon. Leave all files unchanged on refusal.

- [ ] Carry definitions between the final block and the next separator with the item only when the move can remove them from the source and preserve all users safely.
- [ ] Retain refusal for definitions elsewhere, including at the end of the page, when testing any extension to trailing definitions.
- [ ] Test within-document and cross-document moves with trailing definitions and the backtick and NBSP cases. Check targets on success and unchanged bytes on refusal.

See REQ-MOVE-ITEM, REQ-ONE-FIX-OPERATION, REQ-INVALID-ROWS-REPORTED and ADR-READ-BACK-EVERY-EDIT.
