---
title: Decide which paths still need a full CI run
status: todo
type: task
tags:
  - maintainer
discovered_from: mara-xfx1cp
created_at: 2026-12-25T14:15:41Z
---

## Goal

Cut the wall time of CI by giving fewer pull requests a full run.

## Context

Of the 150 pull requests before 2026-12-25, 78 got a full run, 40 only validation and the rest a selection of tests. A validation run takes about 80 s and a full run about 260 s.

`.github/scripts/integration-scope.sh` gives a full run to any path that it does not know. These paths forced the full run most often, counted by pull request, and one pull request can count for several:

| Path | Pull requests |
| --- | --- |
| `.github/` | 26 |
| `AGENTS.md` | 24 |
| `queries/` | 16 |
| `scripts/` | 14 |
| root `Cargo.toml` | 13 |
| `.mara/` | 11 |

## Question for the maintainer

Which of these paths can take a narrower scope?

Recommendation: start with `AGENTS.md`. No test, script or workflow reads it: `git grep AGENTS.md -- crates packages scripts .github queries` finds one code comment. So a pull request that changes only it and documents could take the validation scope. That alone moves up to 24 of 150 pull requests from 260 s to 80 s. `queries/` and `.mara/` feed `mara project validate` and the template tests, so they need a look at which suites read them before they move. `.github/` and `scripts/` should stay full, because a wrong workflow is caught only by running it.

The scope of what a pull request must prove is the maintainer's decision (ADR-CI-CHECKS), which is why this is a question and not a change.

## Tasks

- [ ] Maintainer decides which paths may narrow
- [ ] Narrow them in `integration-scope.sh` with cases in `packages/mara-npm/tests/ci-scope.test.ts`
