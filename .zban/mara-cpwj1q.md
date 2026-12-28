---
title: Release 0.4.1-rc.5
status: in-progress
type: task
priority: high
related:
  - mara-htz8sy
created_at: 2026-12-28T10:45:22Z
---

Publish `0.4.1-rc.5` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow), the first real release through `dev release publish` (`dev` 0.5.1). It carries everything on `main` since `0.4.1-rc.4` (#439 through #444: migrating local builds, checks, CI, and releases onto `dev` 0.5.1 without Nx or `@convesoft/nx-rust`). The maintainer approved this prerelease on 2026-12-28.

- [ ] Passing CI on the release commit
- [ ] Passing dry run of `release.yml` on the release commit
- [ ] Publication, registry checks, tag and GitHub release through `dev release publish`
- [ ] Record the release and close this issue (and `mara-htz8sy`)
