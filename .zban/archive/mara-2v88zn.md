---
title: Validate only, when a pull request changes only the agent rules
status: done
type: task
created_at: 2026-12-25T14:15:41Z
closed_at: 2026-12-25T15:34:57Z
---

## Goal

Cut the wall time of CI by giving fewer pull requests a full run. This issue covers pull requests that change only `AGENTS.md`, documents and issues.

## Context

Found while working on mara-xfx1cp. Of the 150 pull requests from 2026-12-15 to 2026-12-25, 78 got a full run, 40 only validation and the rest a selection of tests. A validation run takes about 80 s and a full run about 260 s.

`.github/scripts/integration-scope.sh` gives a full run to any path that it does not know, and `AGENTS.md` is one. In 8 of the 78 pull requests it was the only such path.

No test, script or workflow reads the file: `git grep AGENTS.md -- crates packages scripts .github queries` finds one code comment. `CLAUDE.md` is a symbolic link to it, so a change shows as `AGENTS.md` alone.

## Decision

The maintainer approved this on 2026-12-25. A pull request takes the validation scope when it changes only `AGENTS.md`, `docs/` and `.zban/`. A push to `main` keeps its full run.

Not part of this change: `queries/` forced the full run alone in 12 of the 78 pull requests and `.mara/` in 4. Both feed `mara project validate` and the template tests, so a look at which suites read them comes first. `.github/` and `scripts/` stay full, because a wrong workflow is caught only by running it.

## Tasks

- [x] Give `AGENTS.md` the scope of documents in `integration-scope.sh`
- [x] Add the cases to `packages/mara-npm/tests/ci-scope.test.ts`
- [x] State the rule in the Continuous integration section
- [x] Show the new scope with the script's tests, because the pull request itself changes the script and so gets a full run

## Summary of Changes

A pull request that changes only `AGENTS.md`, `docs/` and `.zban/` takes the validation scope. A push to `main` keeps its full run. `packages/AGENTS.md` and `README.md` still get a full run.

Proof: `pnpm run checks:fast` exits 0 on `0c19c8b6`. `ci-scope.test.ts` passes its 10 cases, and 2 of them fail without the change to the script. An independent thermo-nuclear review cleared `0c19c8b6`.

Expected effect: 8 of the 150 pull requests of the 10 days to 2026-12-25 changed `AGENTS.md` as their only path with a full run, so about 24 in 30 days. Each of their runs takes about 80 s in place of about 295 s. The count is measured and the effect is inferred from it.

Ruled out:

- `queries/` and `.mara/` in the same scope. Both feed `mara project validate` and the template tests, so which suites read them needs a look first.
- `.github/` and `scripts/`. A wrong workflow is caught only by running it.
