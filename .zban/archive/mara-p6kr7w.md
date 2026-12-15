---
title: Preserve URL queries when validating, moving and repairing MID links
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-j30pfj
created_at: 2026-12-15T18:06:06Z
closed_at: 2026-12-15T19:38:45Z
---

In a lean project, create GOAL-ONE in `docs/a.mara.md`. Substitute its MID from `get GOAL-ONE` for both occurrences of MID in `docs/b.mara.md`.

```markdown
[Inline](a.mara.md?raw=1#MID "Detail") and [Ref][r]

[r]: a.mara.md?raw=1#MID "Detail"
```

Run `project validate`, `item move GOAL-ONE docs/sub/other.mara.md`, then validate again. Both runs falsely report `stale-link-path`. Move preserves both queries, but `project fix` drops them. In an engineering project with REQ-A in a.mara.md and REQ-B in b.mara.md, put `| Derives from | [REQ-A](a.mara.md?raw=1#MID "Detail") |` on REQ-B using REQ-A’s MID. Fix strips the query and title from this valid row.

- [x] Split the query and fragment from the path before percent-decoding. Resolve only the path. For a target in `q?mark.mara.md`, accept `q%3Fmark.mara.md#MID` and diagnose the currently accepted `q?mark.mara.md#MID` as stale. Report the actual path and suggest a correctly encoded replacement that keeps the suffix.
- [x] Validate same-document `?q#MID`, self, inbound and outbound links before and after a cross-directory move. Cover inline links and shared definitions with titles. Check that the intended targets follow the move and only necessary path bytes change.
- [x] Leave valid mentions and relations byte-identical on fix. For a genuinely stale mention, repair only the path, preserving query, fragment, title and label. Keep canonical rewriting for genuinely stale relation rows as specified in `docs/authoring/index.mara.md#fix-repairs`.
- [x] Add real CLI regressions checking files, diagnostics and repair counts, including a second fix with zero changes. Cover validation, move and fix with work counters and scaling tests.
- [x] Document query handling and diagnostics in `docs/validation.mara.md` and repair behavior in `docs/authoring/index.mara.md`.

See REQ-ONE-FIX-OPERATION, REQ-MINIMAL-REWRITE, REQ-MOVE-ITEM and ADR-LINK-DESTINATION-SPELLING.

## Summary of Changes

Validation, move and fix resolve only the path before a query or fragment. Diagnostics suggest the encoded relative path with the original suffix. Fix preserves valid links and changes only the path of a stale mention. Genuinely stale relation rows retain their canonical rewrite.

CLI regressions cover same-page and cross-directory moves, shared definitions, titles, literal and encoded question marks, skipped repairs and a second fix. The fast and full checks passed, including work counts and scaling with up to 64,000 queried links.

## Decisions made

- Share the raw URL split across validation, move and fix. Keep the public link representation and check the whole literal destination before narrowing a mention edit to its path.
