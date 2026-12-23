---
title: Release 0.4.1-rc.2
status: done
type: task
related:
  - mara-450jjb
created_at: 2026-12-23T08:14:04Z
closed_at: 2026-12-23T08:58:38Z
---

Publish `0.4.1-rc.2` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow). It carries everything on `main` since 0.4.1-rc.1. The maintainer asked for this release on 2026-12-23, also to try the live run that publishes the packages of its dry run (mara-450jjb).

- [x] Passing CI on the release commit
- [x] Wall time on omahawk for the release commit, recorded here
- [x] Successful dry run on the release commit
- [x] A live run that reuses that dry run: Prepare links it, and Pack dispatcher, Build and Dry run are skipped
- [x] Publication, registry checks, tag and GitHub release

## Reference measurements

On omahawk (CPUs 0-7) at `268bee388dcaa85a927c50b2cc8e5387b3baf4ed`, the commit of the release branch that sets the version, before its merge. Hyperfine 2.0.0, seed `0x4d415241`. All five rounds passed, Soufflé spanned each read during validation and no run failed. The three 64× work-counter tests passed too.

| 16× operation (3,200 items) | Samples (ms) | Median (ms) | Range (ms) | Limit (ms) |
| --- | --- | ---: | --- | ---: |
| Cold get | 60.424, 60.076, 59.778, 59.740, 60.084 | 60.076 | 59.740–60.424 | 200 |
| Warm get | 1.517, 1.674, 1.504, 1.290, 1.293 | 1.504 | 1.290–1.674 | 20 |
| Cold validation | 149.984, 149.292, 147.312, 148.331, 148.729 | 148.729 | 147.312–149.984 | 1,000 |
| Get after edit | 14.322, 16.852, 16.402, 16.576, 17.554 | 16.576 | 14.322–17.554 | 20 |
| Get during validation | 1.518, 1.707, 1.840, 1.840, 1.751 | 1.751 | 1.518–1.840 | 20 |

The 64× get after an edit (12,800 items) has no limit: 52.101, 53.529, 53.734, 54.733 and 54.221 ms, with median 53.734 ms.

## Summary of Changes

`0.4.1-rc.2` was published on 2026-12-23 by [release run 51290250313](https://github.com/convesoft/mara/actions/runs/51290250313) from `main` commit `2386eaf8144644b8780664ddb371c919bb7dff67`. The maintainer approved the live run and both uses of its `release` environment.

- [CI](https://github.com/convesoft/mara/actions/runs/51285767493) and the [dry run](https://github.com/convesoft/mara/actions/runs/51285947179) passed on that commit. It differs from the measured commit only in `.zban/`.
- Prepare linked that dry run, and Pack dispatcher, Build and Dry run were skipped. Publish started 40 seconds after Prepare, approval included. For 0.4.1-rc.1 that took 17 minutes 13 seconds.
- npm's SHA-1 values and the SHA-256 values of the release assets equal those of the dry run's packages. npm's provenance names the live run and the release commit.
- Both registry checks passed. In all three packages `next` moved from `0.4.1-rc.1` to `0.4.1-rc.2`, and `latest` stayed on `0.4.0`.
- The run created the annotated tag `v0.4.1-rc.2` on that commit and the [GitHub prerelease](https://github.com/convesoft/mara/releases/tag/v0.4.1-rc.2) with the three tarballs and `SHA256SUMS`.
- On omahawk, a fresh `npm install` of `@convesoft/mara@next` initialized a lean project, validated it and ran `verification-snapshot`, and npm verified its signatures and attestations.

## Decisions made

- The reference timings may run before the merge, at a commit that differs from the release commit only in `.zban/`. The maintainer proposed it.
