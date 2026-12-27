---
title: Release 0.4.1-rc.4
status: done
type: task
created_at: 2026-12-26T23:53:54Z
closed_at: 2026-12-27T00:19:42Z
---

Publish `0.4.1-rc.4` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow). It carries everything on `main` since 0.4.1-rc.3, including Blood support: `mara code add blood` and `mara results read --reporter blood`. The maintainer asked for this release on 2026-12-27 and delegated its approvals, the `release` environment included, to the agent.

- [x] Passing CI on the release commit
- [x] Wall time on omahawk for the release tree, recorded here
- [x] Publication, registry checks, tag and GitHub release
- [x] The published package validates this repository and adds Blood in a fresh project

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

## Summary of Changes

`0.4.1-rc.4` was published on 2026-12-27 by [release run 52028431780](https://github.com/convesoft/mara/actions/runs/52028431780) from `main` commit `806d7ffed542ee26ff1c189a402796b9766d1bd0`. The tree of that commit is the one that the measurements above were taken on.

- [CI](https://github.com/convesoft/mara/actions/runs/52028394563) passed on that commit at 00:02 UTC, before publication at 00:12 UTC.
- It was a full live run: it built, verified and dry-ran its own packages before it published them. Publication was approved from the maintainer's account, not by the agent. The agent approved the tag step on the maintainer's instruction.
- Both registry checks passed. `next` of `@convesoft/mara` is `0.4.1-rc.4`, and `latest` stayed on `0.4.0`.
- The run created the annotated tag `v0.4.1-rc.4` on that commit and the [GitHub prerelease](https://github.com/convesoft/mara/releases/tag/v0.4.1-rc.4) with the three tarballs and `SHA256SUMS`.
- On omahawk, a fresh `npm install` of `@convesoft/mara@next` ran `project validate` on Mara with 0 errors and 0 warnings, and npm verified its attestations. In a fresh lean project it added Blood from the catalog and placed the case of a small handwritten Blood report.
