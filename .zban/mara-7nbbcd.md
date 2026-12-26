---
title: Release 0.4.1-rc.4
status: in-progress
type: task
created_at: 2026-12-26T23:53:54Z
---

Publish `0.4.1-rc.4` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow). It carries everything on `main` since 0.4.1-rc.3, including Blood support: `mara code add blood` and `mara results read --reporter blood`. The maintainer asked for this release on 2026-12-27 and delegated its approvals, the `release` environment included, to the agent.

- [ ] Passing CI on the release commit
- [x] Wall time on omahawk for the release tree, recorded here
- [ ] Publication, registry checks, tag and GitHub release
- [ ] The published package validates this repository and adds Blood in a fresh project

## Reference measurements

On omahawk (CPUs 0-7) at the tree of the release: `main` at `0fab38ba497bce3defb553b081c7dc1f053daf36` with the version set to 0.4.1-rc.4. Hyperfine 2.0.0, seed `0x4d415241`. All five rounds passed, Soufflé spanned each read during validation and no run failed. The three 64× work-counter tests passed too.

| 16× operation (3,200 items) | Samples (ms) | Median (ms) | Range (ms) | Limit (ms) |
| --- | --- | ---: | --- | ---: |
| Cold get | 60.345, 60.785, 59.787, 60.251, 59.927 | 60.251 | 59.787–60.785 | 200 |
| Warm get | 1.730, 1.367, 1.330, 1.305, 1.396 | 1.367 | 1.305–1.730 | 20 |
| Cold validation | 148.687, 148.368, 147.420, 147.883, 147.722 | 147.883 | 147.420–148.687 | 1,000 |
| Get after edit | 13.849, 17.425, 17.074, 17.496, 18.191 | 17.425 | 13.849–18.191 | 20 |
| Get during validation | 1.673, 1.746, 1.812, 1.923, 1.969 | 1.812 | 1.673–1.969 | 20 |

The 64× get after an edit (12,800 items) has no limit: 52.590, 54.542, 54.429, 54.861 and 54.404 ms, with median 54.429 ms.
