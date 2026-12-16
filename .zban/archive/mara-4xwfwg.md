---
title: Prevent project fix from rewriting titles, labels and unrelated image URLs
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-j30pfj
created_at: 2026-12-15T18:06:06Z
closed_at: 2026-12-15T20:34:10Z
---

In a lean project, create GOAL-ONE in `docs/a.mara.md`. Try each line separately in `docs/b.mara.md`, replacing every MID with the MID from `get GOAL-ONE`.

```markdown
[Link](old&#46;mara.md#MID "](old.mara.md#MID )")
[![alt](old.mara.md#MID "img")](old&#46;mara.md#MID)
```

Run `project validate`, `project fix` and `project validate` again. Fix reports one repair but changes only the title in the first case and the unrelated image URL in the second. The outer link still reports `stale-link-path`. The same failure occurs with `old\.mara.md` and with lookalikes in labels.

- [x] Repair only the actual, unique literal destination of a stale mention. Keep the existing skip policy for backslash escapes, character references and ambiguous matches, including repeated literal destinations in titles. Skips leave the diagnostic and all bytes intact and count as zero repairs. This covers the open fix work from mara-rhaycg.
- [x] Exercise single- and double-quoted titles, angle-bracket lookalikes, code spans, nested images, HTML tags with quoted attributes and HTML comments inside labels. A closing bracket in HTML can fool `label_end` alone.
- [x] Before writing any file, parse the proposed edits and verify each intended reference’s path, query and fragment suffix, kind and title. Protect every other reference, including those inside a splice spanning a shared definition and its users. Refuse an unsafe plan without changing files.
- [x] Add real CLI tests comparing complete files, diagnostics and counts. Prove that ordinary inline and shared reference repairs change only the destination path, clear the diagnostic and converge in one pass. Check all users of a shared definition and an unrelated reference between them.
- [x] Cover many mentions and shared definitions with work counters and near-linear scaling tests. Document the literal-match limit and read-back checks in `docs/authoring/index.mara.md`.

See REQ-ONE-FIX-OPERATION, REQ-MINIMAL-REWRITE, ADR-READ-BACK-EVERY-EDIT and ADR-LINK-DESTINATION-SPELLING.

## Summary of Changes

- Locate the outer destination from Markdown parser offsets. Compare the proposed references with the plan before writing any file.
- Check replacement conflicts against neighbouring ranges and sort each splice once. The moved hub now includes a page with all users before all definitions.
- Verified skips, successful repairs and refusals in disposable CLI projects. Checked complete files and no-op retries for handwritten items, shared links in nested notes, references before the edit, notes continuing past the edit and labels ending on a continuation or quote line.
- Checked that read-back rejects changes to note labels, hard breaks, link syntax, titles and unrelated targets. Both check scripts passed, including the moved-hub work counters and CPU scaling test with a growing footnote used by every source.

## Decisions made

- Count ambiguous or nonliteral mentions as skipped. Refuse the whole plan if read-back finds a changed unrelated reference, including an image using a repaired definition.
- Compare each mention with its original query, fragment and title. Compare relation repairs with the canonical link.
