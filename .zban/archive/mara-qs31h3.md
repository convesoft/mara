---
title: Run the native release builds beside the dispatcher build
status: done
type: task
created_at: 2026-12-25T14:15:34Z
closed_at: 2026-12-25T15:05:43Z
---

## Goal

Shorten a release from about 12 minutes to about 9 by running its two longest jobs side by side.

## Context

Over the 30 days to 2026-12-25 the release workflow ran 26 times with a median of 11 min 51 s. Measured on dry run 51285947179:

- Pack dispatcher is bound by the WebAssembly build of Soufflé, 226 s.
- Build is bound by the native build of Soufflé, 343 s on x64 and 378 s on arm64, beside one release build of the workspace of about 290 s.
- Build needs Pack dispatcher (`.github/workflows/release.yml:117`) only for the dispatcher tarball that its install verification reads. Nothing that Build compiles depends on it.

So Build waits 226 s for a file that it needs only in its last steps.

Found while working on mara-xfx1cp.

## Approval

The maintainer approved the recommendation below on 2026-12-25. It changes ADR-DISPATCHED-RELEASE.

## Question for the maintainer

May the install verification move to a job of its own that needs both Build and Pack dispatcher, so that the two builds start together?

Recommendation: yes. Every check still gates Dry run and Publish, and the verification reads the same two tarballs. The estimated saving is 226 s less the setup of the new job, about 60 s per platform, so about 2 min 45 s of each release. The estimate is inferred from the step times above and not measured.

What it changes:

- The job names and artifacts that `release-find-dry-run.sh` reads, and the tests of `packages/mara-npm/tests/workflow.test.ts` that pin them.
- The order in which a tarball is built, verified and recorded. This order is part of what a live run trusts when it reuses the packages of a dry run, which is why this is a question and not a change.

Not an option: a cache for either Soufflé build. The release restores no cache by decision, so that it builds with its pinned compiler (ADR-SOUFFLE-USER-CACHE).

## Tasks

- [x] Maintainer decides
- [x] Split the install verification into its own job
- [x] Prove it with a dry run

## Design

- Pack dispatcher and Build both need only Prepare, and both are skipped when Prepare found a dry run. Build had relied on Pack dispatcher for that skip.
- Pack dispatcher uploads `npm-dispatcher`. Build uploads its unverified package as `native-<os>`, outside the `npm-*` that Dry run, Publish and Tag download.
- Verify install needs both. It downloads the two packages, verifies the installation, records the checksums and uploads `npm-<os>` with the same content as before.
- Dry run needs Verify install. `release-find-dry-run.sh` reads the Verify install jobs, which now upload `npm-<os>`.
- Ruled out: uploading the checksums alone from Verify install and the native package as `npm-<os>` from Build. An unverified package would then carry a name of the verified ones, and the scripts would need a new artifact name.

## Summary of Changes

Build and Pack dispatcher both start after Prepare. The new job Verify install waits for both, verifies the installation of the two packages and uploads `npm-<os>` as Build did before. Changes ADR-DISPATCHED-RELEASE in place.

Proof: dry run [51802200863](https://github.com/convesoft/mara/actions/runs/51802200863) of this change with the unpublished version `0.4.1-rc.99` passed every job through Dry run and skipped Publish, Registry check and Tag. `pnpm run checks:fast` exits 0 on `c7234069`.

| Run | Shape | Start to end of Dry run | Pack dispatcher | Build x64 | Verify install x64 |
| --- | --- | --- | --- | --- | --- |
| [51795785151](https://github.com/convesoft/mara/actions/runs/51795785151) on `main`, the same day | Build after Pack dispatcher | 18 min 13 s | 208 s | 605 s | within Build |
| 51802200863 | Side by side | 15 min 20 s | 345 s | 569 s | 76 s |

That is one run per side. The saving is the time of Pack dispatcher less the new job with its wait for a runner, about 85 s. Pack dispatcher took 201 to 377 s in the 12 runs since it began to build Soufflé's WebAssembly module on 2026-11-25, so a release saves 2 to 5 minutes. The earlier figure of 11 min 51 s was the median of 30 days, half of them before that build.

The two Verify install jobs add about 2.5 minutes of runner time to a release.

Ruled out:

- Uploading the checksums alone from Verify install and the native package as `npm-<os>` from Build. An unverified package would carry the name of the verified ones.
- A cache for either Soufflé build. The release restores none by decision (ADR-SOUFFLE-USER-CACHE).

Not done: Build still builds Soufflé and the workspace on one runner, 535 s on x64 in the dry run. Whether two jobs would build them faster is not measured.
