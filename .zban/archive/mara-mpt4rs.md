---
title: Let tracker-only pull requests skip the local checks
status: done
type: task
created_at: 2026-12-24T09:21:47Z
closed_at: 2026-12-24T09:23:01Z
---

Goal: a pull request that changes only `.zban/` reaches `main` without work that cannot find a defect in it.

Context: AGENTS.md had no exception for tracker updates. On 2026-12-24 the tracker pull request #254 ran the full local checks three times and two independent reviews, and a correction of three sentences started a fourth run. The local checks read no file of `.zban/` but `zban check`. The first review of #254 did find a defect in a new issue, so review stays where an issue is added or its scope changes.

- [x] AGENTS.md says that a pull request that changes only `.zban/` runs `zban check` in place of the local checks
- [x] AGENTS.md says that it needs independent review only when it adds an issue or changes the scope of one

The maintainer chose both rules on 2026-12-24. Required CI is unchanged.

## Summary of Changes

AGENTS.md gains one bullet under "Pull requests": a pull request that changes only `.zban/` runs `zban check` in place of the local checks, and needs independent review only when it adds an issue or changes the scope of one. No Mara item changes: `docs/distribution.mara.md` links to this section for the review rule and states none of its own.

Checks: `zban check` and one full `pnpm run checks` with `NEXTEST_PROFILE` unset.

## Decisions made

- Tracker-only pull requests run `zban check` in place of the local checks (maintainer, 2026-12-24).
- They need independent review only when they add an issue or change the scope of one (maintainer, 2026-12-24). Rejected: no review for any tracker pull request, because the first review of #254 found a task that no test could satisfy.
- This change merges after the local checks without independent review (maintainer, 2026-12-24).
