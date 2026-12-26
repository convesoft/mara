---
title: File the last observations of the cleanup as issues
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-26T22:10:36Z
---

Goal: every defect and open decision that the last pull requests of the cleanup met and did not settle is an issue that someone can pick up without their reports, or this issue says why it needs none.

Context: the pull requests up to #432 left 13 notes outside the scope of each. No code, test or page of `docs/` changes here, and no Mara item.

- [ ] Check each note against `main`
- [ ] File it, add it to the issue that tracks it already, or give the reason for neither
- [ ] `zban check` passes
