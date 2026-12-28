---
title: Release 0.4.1-rc.5
status: done
type: task
priority: high
related:
  - mara-htz8sy
created_at: 2026-12-28T10:45:22Z
closed_at: 2026-12-28T11:20:00Z
---

Publish `0.4.1-rc.5` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow), the first real release through `dev release publish` (`dev` 0.5.1). It carries everything on `main` since `0.4.1-rc.4` (#439 through #444: migrating local builds, checks, CI, and releases onto `dev` 0.5.1 without Nx or `@convesoft/nx-rust`). The maintainer approved this prerelease on 2026-12-28.

- [x] Passing CI on the release commit
- [x] Passing dry run of `release.yml` on the release commit
- [x] Publication, registry checks, tag and GitHub release through `dev release publish`
- [x] Record the release and close this issue (and `mara-htz8sy`)

## Summary of Changes

`0.4.1-rc.5` was published on 2026-12-28 by [release run 52281467755](https://github.com/convesoft/mara/actions/runs/52281467755) from `main` commit `7c965d5bf8e45feaf0cf4d9c22276655f8fb5207`.

- [CI](https://github.com/convesoft/mara/actions/runs/52279459117) passed 16/16 on `7c965d5bf8e45feaf0cf4d9c22276655f8fb5207`, and [dry run 52279868959](https://github.com/convesoft/mara/actions/runs/52279868959) passed all 8 dry-run jobs using `dev` `0.5.1`.
- The live run reused the verified packages from dry run `52279868959`, ran `Publish` through `dev release publish`, and passed `Registry check` on both `ubuntu-22.04` and `ubuntu-22.04-arm`.
- Tag `v0.4.1-rc.5` points to `7c965d5bf8e45feaf0cf4d9c22276655f8fb5207`, and the [GitHub prerelease](https://github.com/convesoft/mara/releases/tag/v0.4.1-rc.5) holds the three tarballs and `SHA256SUMS` matching the three tarballs on npm.
- `next` of `@convesoft/mara` is `0.4.1-rc.5` while `latest` stays on `0.4.0`, and `npm install @convesoft/mara@0.4.1-rc.5` installs and prints the version.
- Proof command: `pnpm exec zban check` (PASS, `.zban/`-only recording change). Approaches ruled out: starting a fresh full live build instead of reusing dry run `52279868959`.
