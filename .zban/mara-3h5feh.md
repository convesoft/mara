---
title: Recreate AGENTS.md from the increment template
status: in-progress
type: task
created_at: 2026-12-24T23:39:49Z
---

Goal: AGENTS.md has the sections the current increment skills read, so that they find the commands, the verification paths, the review rule and the default models where they look.

Context: increment's starter `templates/AGENTS.md` now has a Verification section, a Review line with sensitive paths, and a Delegation table of default models per kind of child. AGENTS.md predates them and keeps its rules under other headings. The maintainer chose the models, the sensitive paths and the hand-in in the session. No rule of the repository changes otherwise.

- [x] AGENTS.md has the template's sections in its order: Project, Commands, Verification, Work & intent tracking, Git & hand-in, Delegation, Repo invariants & sharp edges. The managed Nx block stays
- [x] The Commands table has the template's columns, with each report in the row of the command that writes it
- [x] Verification names the checks this repository uses for a change
- [x] Git & hand-in states the review rule, what it exempts and the sensitive paths
- [x] Delegation names the five default models
- [x] The link from `docs/distribution.mara.md` to the review rule points at the renamed section
- [x] `pnpm run checks:fast` exits 0
