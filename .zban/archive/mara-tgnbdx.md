---
title: Release 0.4.1-rc.3
status: done
type: task
created_at: 2026-12-25T13:49:25Z
closed_at: 2026-12-25T14:25:48Z
---

Publish `0.4.1-rc.3` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow). It carries everything on `main` since 0.4.1-rc.2, including the `scan_input` and `scan_hash` facts. Until a release has them, a local `mara` wrapper runs a build of `main` in the Mara and Ripple checkouts. The maintainer asked for this release on 2026-12-25 and delegated its approvals, the `release` environment included, to the agent.

- [x] Passing CI on the release commit
- [x] Wall time on omahawk for the release commit, recorded here
- [x] Successful dry run on the release commit
- [x] Publication, registry checks, tag and GitHub release
- [x] Mara and Ripple validate with the published release, so that the local build can go (`rpl-ak9ged` in Ripple)

## Earlier measurements at 11355cb

On omahawk (CPUs 0-7) at `11355cbdb160b61b5275e96c7199d7cee925704b`, the first candidate, before `main` moved. Hyperfine 2.0.0, seed `0x4d415241`. All five rounds passed, Soufflé spanned each read during validation and no run failed. The three 64× work-counter tests passed too.

| 16× operation (3,200 items) | Samples (ms) | Median (ms) | Range (ms) | Limit (ms) |
| --- | --- | ---: | --- | ---: |
| Cold get | 84.619, 75.606, 72.545, 78.198, 74.686 | 75.606 | 72.545–84.619 | 200 |
| Warm get | 1.456, 1.530, 1.238, 1.352, 1.508 | 1.456 | 1.238–1.530 | 20 |
| Cold validation | 187.245, 167.917, 169.400, 166.758, 187.638 | 169.400 | 166.758–187.638 | 1,000 |
| Get after edit | 14.099, 17.686, 17.226, 17.283, 18.378 | 17.283 | 14.099–18.378 | 20 |
| Get during validation | 2.028, 2.157, 2.683, 1.706, 2.041 | 2.041 | 1.706–2.683 | 20 |

The 64× get after an edit (12,800 items) has no limit: 55.074, 54.888, 54.275, 54.979 and 55.916 ms, with median 54.979 ms.

The medians of the cold get and the cold validation are 26% and 14% above those of 0.4.1-rc.2 (60.076 and 148.729 ms). The cause was not investigated.

## Reference measurements

On omahawk (CPUs 0-7) at the release commit `79c3ea88b0b09cc8ae21100360d188b5def7a948`, with the same Hyperfine and seed. It changes no Rust code from `11355cb`. All five rounds passed, Soufflé spanned each read during validation and no run failed. The three 64× work-counter tests passed too.

| 16× operation (3,200 items) | Samples (ms) | Median (ms) | Range (ms) | Limit (ms) |
| --- | --- | ---: | --- | ---: |
| Cold get | 122.668, 93.855, 160.332, 66.965, 66.182 | 93.855 | 66.182–160.332 | 200 |
| Warm get | 1.905, 1.740, 2.031, 1.842, 1.547 | 1.842 | 1.547–2.031 | 20 |
| Cold validation | 182.024, 152.970, 208.060, 153.461, 166.042 | 166.042 | 152.970–208.060 | 1,000 |
| Get after edit | 14.304, 17.727, 19.597, 17.697, 19.996 | 17.727 | 14.304–19.996 | 20 |
| Get during validation | 5.240, 3.031, 1.765, 1.994, 1.739 | 1.994 | 1.739–5.240 | 20 |

The 64× get after an edit (12,800 items) has no limit: 53.667, 54.715, 60.673, 55.258 and 60.430 ms, with median 55.258 ms.

The samples spread more than those of 0.4.1-rc.2, and the slowest get after an edit was 0.004 ms below its limit. The cause was not investigated.

## Summary of Changes

`0.4.1-rc.3` was published on 2026-12-25 by [release run 51795785151](https://github.com/convesoft/mara/actions/runs/51795785151) from `main` commit `79c3ea88b0b09cc8ae21100360d188b5def7a948`. The agent approved both uses of its `release` environment on the maintainer's instruction.

- [CI](https://github.com/convesoft/mara/actions/runs/51794999594) passed on that commit before publication.
- `main` moved during the first dry run ([51794917457](https://github.com/convesoft/mara/actions/runs/51794917457), cancelled). The maintainer asked not to repeat dry runs, so the live run was a full run: it built, verified and dry-ran its own packages before it published them.
- Both registry checks passed. `next` of `@convesoft/mara` is `0.4.1-rc.3`, and `latest` stayed on `0.4.0`.
- The run created the annotated tag `v0.4.1-rc.3` on that commit and the [GitHub prerelease](https://github.com/convesoft/mara/releases/tag/v0.4.1-rc.3) with the three tarballs and `SHA256SUMS`.
- On omahawk, a fresh `npm install` of `@convesoft/mara@next` ran `project validate` on Mara and on Ripple (`44dabb8`) with 0 errors and 0 warnings, and npm verified its attestations.

## Decisions made

- When other pull requests are merging, a full live run avoids repeated dry runs, because it stays on the commit it was dispatched on.
