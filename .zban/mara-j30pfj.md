---
title: Make move and fix preserve link targets, titles and relation rows
status: in-progress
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

Goal: `item move` rewrites the destination of a link to the moved item also when the link's title holds the same text.

Context: found by the review of mara-esxqzv at `c69ab14` and rated exotic, so it went to the backlog under the maintainer's rules of 2026-11-15. Nothing here starts without the maintainer. Code: `crates/mara-engine/src/relink/links.rs:20`. Related: mara-rhaycg has the same shape in `project fix`.

Reviewer's reproduction: given `[REQ-X](a.mara.md#MID "(a.mara.md#MID)")`, moving REQ-X to `c.mara.md` rewrites the parenthesized URL in the title instead of the destination. The command succeeds; subsequent validation reports `stale-link-path`. This requires the unusual duplicated destination inside the title.

- [ ] The move rewrites the destination, and a test covers a title that repeats it

## mara-m1r77q

Retain the explicit engineering example with two forms of the same target. Decide how fix handles duplicate rows without losing metadata.

- [ ] In an engineering project, fix two `Refines` rows naming the same item by ID and by a stale link with the correct MID. Decide whether to skip the repair or remove the duplicate and document it in `docs/authoring/index.mara.md#fix-repairs`.

## mara-h8bc9x

Move definitions immediately after the final block with the item and retain the refusal for definitions elsewhere.

- [ ] Move the definitions between the item's last block and the next separator together with the item, and remove them from the source
- [ ] Keep the refusal for definitions elsewhere, such as at the end of the page
- [ ] A test of `item move` for an item that ends with its definitions, to another document and within its own

## mara-y9yz9c

Retain the destination of relative links to ordinary files and images after moving to another directory.

- [ ] Rewrite the path of every relative link and image destination in the moved item, inline or through a definition inside it, so it names the same file from the destination
- [ ] A test of `item move` to another directory with a link to a plain file and an image
- [ ] Remove the limit sentence from `docs/authoring/index.mara.md#move-and-rename-edits`

## mara-rhaycg

Test repair and move against ambiguous destinations. Preserve the separate decision on escaped references in project fix.

- [ ] For backslash escapes, character references and repeated destinations in titles during `project fix`, locate the written destination from parser events or document the remaining ambiguity.

See REQ-MOVE-ITEM, REQ-ONE-FIX-OPERATION, REQ-INVALID-ROWS-REPORTED, ADR-READ-BACK-EVERY-EDIT.
