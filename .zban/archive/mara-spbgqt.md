---
title: Run only validation in CI for pushes to main that change only issues
status: done
type: task
created_at: 2026-12-25T11:53:49Z
closed_at: 2026-12-25T11:56:25Z
---

Goal: a push to `main` that changes only `.zban/` runs project validation and `zban check`, as its pull request did, and a release still needs a full run of the code that it publishes.

Mara items: ADR-CI-CHECKS, ADR-COUNTERS-GATE-PULL-REQUESTS. Both are Accepted and change here, so the maintainer decides by merging. The maintainer asked for the change on 2026-12-25 in an audit of compute use.

Context: from 2026-12-22 to 2026-12-25, 17 of 64 sampled pushes to `main` changed only `.zban/` and used 421 of 1,653 runner minutes of CI on `main`.

- [x] `integration-scope.sh` gives such a push the scope `validate`, and any other push or an unknown range the scope `full`, with tests
- [x] The release documentation says which commit needs the full run

## Summary of Changes

- `.github/scripts/integration-scope.sh` compares a push with the commit before it. Only `.zban/` changed: scope `validate`. Otherwise, or when the previous commit is unknown: scope `full`, as before.
- `packages/mara-npm/tests/ci-scope.test.ts` runs the script in a disposable repository for four pushes.
- ADR-CI-CHECKS, ADR-COUNTERS-GATE-PULL-REQUESTS and the release steps name the exception. A release of a commit that changes only `.zban/` also needs the full run of the last commit that changes anything else.

Measured: 25 pull requests with the scope `validate` took a median of 2.4 runner minutes, at most 2.8. At that cost the 17 pushes would have used about 41 instead of 421. `pnpm run checks:fast` passed. Not run: a real push to `main`, which only the merge can start.

Ruled out: the same for `docs/`, because packages contain it and no sampled push changed it without code. Also `paths-ignore` on the workflow, because a commit would then have no CI result at all.
