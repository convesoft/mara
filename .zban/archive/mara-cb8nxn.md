---
title: Refresh the coverage baseline only after merges that change more than issues
status: done
type: task
related:
  - mara-jc2nb8
created_at: 2026-12-25T11:57:16Z
closed_at: 2026-12-25T11:59:18Z
---

Goal: a merge that changes only `.zban/` neither starts a refresh of the coverage baseline nor stops the refresh of the code before it, in CI and on the maintainer's machine.

Mara items: ADR-NX-RUST-TASKS. The maintainer asked for this on 2026-12-25 in an audit of compute use.

Context: on 2026-12-25 the refresh of #298 was cancelled after 2 minutes by the merge of #297, which changed only issues. The refresh of #297 was cancelled after 10 minutes by #300, also only issues, and that of #300 after 12 minutes by #299. None published a baseline.

- [x] Such a push starts no run of `coverage.yml`, and a refresh still publishes when only such commits followed it
- [x] `scripts/refresh-coverage-baseline.sh` does not count such commits as distance to `main`

## Summary of Changes

- `coverage.yml` ignores pushes that change only `.zban/`. A refresh publishes while `main` holds the same files outside `.zban/`, where it required the same commit. Without that, an issue-only merge during a refresh would leave no baseline at all, because it starts no refresh of its own.
- `scripts/refresh-coverage-baseline.sh` leaves commits that change only `.zban/` out of the distance to `main`: 26 of 118 commits since 2026-12-22.

Proof: the publication step, run in a disposable repository, publishes at the tip and after an issue-only commit, and refuses after a commit of code. `pnpm run checks:fast` passed. Not run: the workflow on a push to `main`, which only the merge can start.

Measured before: 3 of 13 sampled refreshes followed an issue-only merge and used 65 of 224 runner minutes.

Ruled out: the same for `docs/`, whose pages the tests of `docs-checks` read, and letting every refresh finish instead of cancelling it, which spends more in a series of merges.
