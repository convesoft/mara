---
title: Merge the duplicates in the npm packer and its tests
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:01:04Z
---

An audit of the repository at `11355cbd` found six duplicates in `packages/mara-npm/scripts/pack.mjs` and five files of `packages/mara-npm/tests`.

Outcome: each repeated piece exists once, the packer writes the same tarballs and the tests test what they tested before.

- [ ] `pack.mjs`: take the manifest's `files` from `dispatcherFiles`
- [ ] `dry-run.test.ts`, `publish.test.ts`: share the tarball fixture of a test file as `suiteTarballs` in `support.ts`
- [ ] `support.ts`: drop the `/graphql` route of the GitHub stub, which gives the same answer as its fallback
- [ ] `test-evidence.test.ts`: use `git` of `support.ts`
- [ ] `dependency-builds.test.ts`: drop the Git identity that `environment` already sets
- [ ] `workflow.test.ts`: read a job's block in one place
- [ ] Compare the packed tarball, the test counts and the verification snapshot with the base

How the copies differ:

- **Missing job.** In `workflow.test.ts`, `matrix` failed when `release.yml` has no such job, and `steps` returned an empty text. The failure wins. Every test that failed before still fails, and a test that only looks for absent text can no longer pass on a missing job.
- **Commit identity.** The commits of `dependency-builds.test.ts` already had the author and committer of `environment`, because Git prefers those variables to `user.name` and `user.email`.
