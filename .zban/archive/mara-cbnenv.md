---
title: Release 0.4.1-rc.1
status: done
type: task
blocked_by:
  - mara-d3zzdg
created_at: 2026-12-22T20:35:10Z
closed_at: 2026-12-22T21:44:18Z
---

Publish `0.4.1-rc.1` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow). It carries everything on `main` since 0.4.0. The maintainer asked for this release and approved the merge, the live run and its `release` environment on 2026-12-22.

- [x] Passing CI on the release commit
- [x] Wall time on omahawk at the release commit, recorded here
- [x] Successful dry run on the release commit
- [x] Publication, registry checks, tag and GitHub release

## Summary of Changes

`0.4.1-rc.1` was published on 2026-12-22 by [release run 51172341628](https://github.com/convesoft/mara/actions/runs/51172341628) from `main` commit `440de6e0c0cff334b7f59fb0ee2f56ced91cd8ab`.

- [CI](https://github.com/convesoft/mara/actions/runs/51165671549) and the [dry run](https://github.com/convesoft/mara/actions/runs/51168892297) passed on that commit. Both had also passed on `7a197cc`, but `main` moved to `440de6e` before the live run, so the dry run and the measurements were repeated.
- Both registry checks passed. In all three packages `next` moved from `0.4.0-rc.2` to `0.4.1-rc.1`, and `latest` stayed on `0.4.0`.
- The run created the annotated tag `v0.4.1-rc.1` on that commit and the [GitHub prerelease](https://github.com/convesoft/mara/releases/tag/v0.4.1-rc.1) with the three tarballs and `SHA256SUMS`.
- On omahawk, a fresh `npm install` of `@convesoft/mara@next` initialized a lean project, validated it and ran `verification-snapshot`.

## Reference measurements

On omahawk (CPUs 0-7) at `440de6e`, with Hyperfine 2.0.0 and seed `0x4d415241`, all five rounds passed and Soufflé spanned each read during validation. No run failed. The three 64× work-counter tests and the full checks passed too. The full checks took unchanged functional results from the Nx cache and ran the 45 performance tests again.

| 16× operation (3,200 items) | Samples (ms) | Median (ms) | Range (ms) | Limit (ms) |
| --- | --- | ---: | --- | ---: |
| Cold get | 60.346, 60.600, 60.326, 60.645, 60.234 | 60.346 | 60.234–60.645 | 200 |
| Warm get | 1.372, 1.418, 1.358, 1.441, 1.308 | 1.372 | 1.308–1.441 | 20 |
| Cold validation | 148.335, 148.908, 148.995, 148.599, 148.329 | 148.599 | 148.329–148.995 | 1,000 |
| Get after edit | 13.778, 16.562, 16.635, 16.705, 17.195 | 16.635 | 13.778–17.195 | 20 |
| Get during validation | 1.904, 1.859, 1.703, 1.779, 1.559 | 1.779 | 1.559–1.904 | 20 |

The 64× get after an edit (12,800 items) has no limit: 52.530, 54.307, 54.257, 54.513 and 54.332 ms, with median 54.307 ms.

## Decisions made

- None.
