---
title: Preserve file and image targets and rewrite the actual destination on item move
status: done
type: bug
priority: high
parent: mara-qzp1gd
related:
  - mara-j30pfj
discovered_from: mara-5sqeze
created_at: 2026-12-15T13:57:08Z
closed_at: 2026-12-15T14:40:07Z
---

Split from mara-j30pfj during the alpha.2 review. Both successful writes violate REQ-MOVE-ITEM. Apply ADR-LINK-DESTINATION-SPELLING to move. Leave project fix, duplicate rows and carrying definitions outside the item in mara-j30pfj.

Reproduced at 8c96c96 in two valid lean projects. Create GOAL-ONE in docs/a.mara.md and run `item move GOAL-ONE docs/sub/c.mara.md`.

- With files docs/overview.txt and docs/example.svg, the body `[Read](overview.txt) ![example](example.svg)` stays unchanged. Both links break. Validation reports zero errors and warnings.
- In docs/other.mara.md, use `[GOAL-ONE](a.mara.md#MID "(a.mara.md#MID)")` with the item's MID in both places. Only the title changes to `"(sub/c.mara.md#MID)"`. Validation reports `stale-link-path`.

- [x] Rebase relative file and image paths, inline and in definitions inside the moved item. Verify that `../overview.txt` and `../example.svg` resolve to the original files. Keep external URLs unchanged.
- [x] Rewrite the literal inbound destination to `sub/c.mara.md#MID`. Preserve the title, label, fragment and all unrelated bytes. Keep support for escaped punctuation.
- [x] If a required change cannot be made safely, refuse before writing any file. Keep the refusal for references defined outside the item.
- [x] Add real CLI regression tests in `crates/mara/tests/relink/moving.rs` for both reproductions, shared in-item definitions, external URLs and byte-identical refusal. Check the actual files as well as validation.
- [x] Update `docs/authoring/index.mara.md#move-and-rename-edits` and reconcile ADR-LINK-DESTINATION-SPELLING with REQ-MOVE-ITEM. Cover the new paths in move work counters and scaling tests, including many links to one target.

## Decisions made

- For REQ-MOVE-ITEM, refuse a fragment-only heading link across files. The heading could stay or move, so name a file or use a MID.
- Under ADR-LINK-DESTINATION-SPELLING, match the parsed destination after the label and preserve the query and fragment spelling. Keep the unique literal rule for project fix.
- Check the moved item's parsed reference kinds, targets and titles before writing, including on retry. Matching item bytes alone cannot detect a conflicting definition in the destination.

## Summary of Changes

- Rebased relative links and images through path-only edits, including shared definitions. Located inbound and outbound destinations after the label so a repeated title stays intact.
- Exercised real files, whole-document comparisons, validation, interrupted moves and byte-identical refusals through the CLI. Verified that a conflicting destination definition also blocks a retry.
- Passed project fix, schema and project validation, enforcement inspection, zban check, fast and full local checks on omair, and the 64× hub work counters. The growth test now moves many links and images to the same targets.

- Kept an explicit filename for ordinary links into the destination document, including heading links on a second move. Added a pre-write comparison of surrounding references to catch a path-like string in an HTML label. Regression tests also cover a retry with a shadowing definition.

Compared surrounding references against the exact links selected by the move. A text field can contain the same Markdown as a body mention without declaring an inbound link. A regression test covers both the source and another edited document.
