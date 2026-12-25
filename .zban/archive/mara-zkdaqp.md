---
title: Merge the duplicates in the npm packer and its tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:01:04Z
closed_at: 2026-12-25T19:05:19Z
---

An audit of the repository at `11355cbd` found six duplicates in `packages/mara-npm/scripts/pack.mjs` and five files of `packages/mara-npm/tests`.

Outcome: each repeated piece exists once, the packer writes the same tarballs and the tests test what they tested before.

- [x] `pack.mjs`: take the manifest's `files` from `dispatcherFiles`
- [x] `dry-run.test.ts`, `publish.test.ts`: share the tarball fixture of a test file as `suiteTarballs` in `support.ts`
- [x] `support.ts`: drop the `/graphql` route of the GitHub stub, which gives the same answer as its fallback
- [x] `test-evidence.test.ts`: use `git` of `support.ts`
- [x] `dependency-builds.test.ts`: drop the Git identity that `environment` already sets
- [x] `workflow.test.ts`: read a job's block in one place
- [x] Compare the packed tarball, the test counts and the verification snapshot with the base

How the copies differ:

- **Missing job.** In `workflow.test.ts`, `matrix` failed when `release.yml` has no such job, and `steps` returned an empty text. The failure wins. Every test that failed before still fails, and a test that only looks for absent text can no longer pass on a missing job.
- **Commit identity.** The commits of `dependency-builds.test.ts` already had the author and committer of `environment`, because Git prefers those variables to `user.name` and `user.email`.

## Summary of Changes

All six duplicates are merged, with 18 fewer lines outside `.zban/`. No Mara item changes and no marker moves.

Proof, on Linux x64 against the base `a087ed5a`:

- `pnpm run checks:fast` passed before and after, with the same 1,066 nextest and 238 Vitest cases by name and result. The second run took the 225 cases of `mara-engine`, which did not change, from the Nx cache.
- `mara-npm:pack-dispatcher` wrote the same bytes before and after, with SHA-256 `33a696b11791f516e10214d08cc8f7b45d1741280487f2459ac554e6421ced77`. The native package was not packed, because its code did not change.
- `verification-changes` and `test-changes` returned only their `complete` row.
- With a misspelled job in "no failure of a job or step before Publish is ignored", the old `steps` passed all 34 workflow tests. The new one fails with `release.yml has no job dry-runx`.

Ruled out: a test for the missing job, because `steps` is a helper inside one test file and its assertion runs in each test that calls it.

Two reported bugs sit in the same files and stay as they are. The matrix test never reads `runs-on`, so a job fixed to one image passes, and `run` in `support.ts` can split a UTF-8 character between chunks.
