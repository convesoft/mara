---
title: Prevent project fix from rewriting titles, labels and unrelated image URLs
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-j30pfj
created_at: 2026-12-15T18:06:06Z
---

In a lean project, create GOAL-ONE in `docs/a.mara.md`. Try each line separately in `docs/b.mara.md`, replacing every MID with the MID from `get GOAL-ONE`.

```markdown
[Link](old&#46;mara.md#MID "](old.mara.md#MID )")
[![alt](old.mara.md#MID "img")](old&#46;mara.md#MID)
```

Run `project validate`, `project fix` and `project validate` again. Fix reports one repair but changes only the title in the first case and the unrelated image URL in the second. The outer link still reports `stale-link-path`. The same failure occurs with `old\.mara.md` and with lookalikes in labels.

- [ ] Repair only the actual, unique literal destination of a stale mention. Keep the existing skip policy for backslash escapes, character references and ambiguous matches, including repeated literal destinations in titles. Skips leave the diagnostic and all bytes intact and count as zero repairs. This covers the open fix work from mara-rhaycg.
- [ ] Exercise single- and double-quoted titles, angle-bracket lookalikes, code spans, nested images, HTML tags with quoted attributes and HTML comments inside labels. A closing bracket in HTML can fool `label_end` alone.
- [ ] Before writing any file, parse the proposed edits and verify each intended reference’s path, query and fragment suffix, kind and title. Protect every other reference, including those inside a splice spanning a shared definition and its users. Refuse an unsafe plan without changing files.
- [ ] Add real CLI tests comparing complete files, diagnostics and counts. Prove that ordinary inline and shared reference repairs change only the destination path, clear the diagnostic and converge in one pass. Check all users of a shared definition and an unrelated reference between them.
- [ ] Cover many mentions and shared definitions with work counters and near-linear scaling tests. Document the literal-match limit and read-back checks in `docs/authoring/index.mara.md`.

See REQ-ONE-FIX-OPERATION, REQ-MINIMAL-REWRITE, ADR-READ-BACK-EVERY-EDIT and ADR-LINK-DESTINATION-SPELLING.
