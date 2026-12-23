---
title: Publish the packages that the dry run built
status: done
type: feature
related:
  - mara-cbnenv
created_at: 2026-12-22T20:59:25Z
closed_at: 2026-12-23T07:14:28Z
---

A live run of `.github/workflows/release.yml` builds, packs and verifies again what the dry run on the same commit already verified. For 0.4.0 that took about 14 of 18 minutes, without the wait for approval (live run 49821998434, dry run 49812096129). Let the live run publish the tarballs of the dry run when both have the same commit. This is for a release after 0.4.1-rc.1.

Follow ADR-DISPATCHED-RELEASE and `docs/distribution.mara.md#release-workflow`. The maintainer decided on 2026-12-22:

- The dry run and the live run stay two separate dispatches on `main`. A dry run still cannot publish.
- On the commit of a successful dry run, the live run reuses its tarballs.
- When `main` has moved since the dry run, the live run is a full run on the new commit: it packs, builds, verifies and runs the npm dry run and the notes preview before it publishes.

The checksums lie beside the tarballs in the artifacts, so they prove nothing about the run that made them. Trust comes from checking that run first.

## Tasks

- [x] In Prepare of a live run, look for the dry run through the GitHub API: a successful manual dispatch of `release.yml` on `main`, with the commit of the live run, whose Dry run job passed. Print its link and whether the run reuses it or is full, because npm provenance links only to the publishing run
- [x] With such a dry run, skip Pack dispatcher and Build. Publish and Tag download its artifacts, with `actions: read` and no wider permission, and keep the checks of `release-tarballs.sh collect`
- [x] Without one, or when its artifacts are missing or expired (GitHub keeps them for 90 days), do the full run. Publish waits for its Dry run job too. A failed lookup stops the run and never reads as absence
- [x] Keep the choice when failed jobs are rerun, so that a partial publication continues with the same tarballs
- [x] Test reuse, and a full run after another commit, branch or workflow, a failed run, an earlier live run and missing artifacts, with the loopback GitHub server of `packages/mara-npm/tests`
- [x] Update ADR-DISPATCHED-RELEASE and `docs/distribution.mara.md#release-workflow`. A dry run on the published commit is then no longer required beforehand. CI and the wall time on omahawk still are
- [x] Rehearse on GitHub as far as possible without publishing, and record what only the next release can show

## Rejected

- One run that waits for approval between the dry run and publication. Approval would be the only step before publication, and a waiting run holds up later runs of the ref.
- Release branches or a commit input, so that both runs keep their commit while `main` moves. Checking out an older commit from `main` gives npm provenance the wrong commit. A branch gives the right one but needs a wider branch policy and its own protection.

## Summary of Changes

- `.github/scripts/release-find-dry-run.sh`, a step of Prepare in live runs, finds the dry run, prints its link or that the run is full, and outputs its ID and artifact IDs.
- `.github/workflows/release.yml`: Pack dispatcher, and with it Build and Dry run, is skipped with a dry run to reuse. Without one, Publish waits for the run's own Dry run job. Publish, Registry check and Tag name the results they need, because GitHub otherwise skips every job after a skipped ancestor. Prepare, Publish and Tag got `actions: read`.
- `.github/actions/release-tarballs` takes a run ID and artifact IDs, and still checks with `release-tarballs.sh collect`.
- Tests: `find-dry-run.test.ts` runs the script with the real `gh` against the loopback GitHub server. `workflow.test.ts` evaluates the job conditions of release.yml.
- ADR-DISPATCHED-RELEASE and `docs/distribution.mara.md#release-workflow` describe both kinds of live run.

## Rehearsal

All on GitHub on 2026-12-23, from temporary commits on the issue branch, which the branch reverts. The rehearsal workflows copied the `needs`, `if`, outputs, lookup step and tarball action from release.yml, with read-only permissions, no environment and no publish or tag command.

- Dry-run dispatch of release.yml as 0.4.1-rc.2 on the branch (51270789937): passed; Publish, Registry check and Tag were skipped.
- Reuse on the commit of 0.4.1-rc.1 (51270791757): found dry run 51168892297, not live run 51172341628, and skipped Pack dispatcher, Build and Dry run. Publish failed on purpose. After a rerun of failed jobs, Publish and Tag took the same artifact IDs and SHA-256 sums, and all later jobs ran.
- Full run (51270791761): a failed Build, then a failed Dry run, each kept Publish skipped. The next rerun of failed jobs went through to Tag.
- Failed lookup (51270791818): Prepare failed and every later job was skipped.

Only the next release can show the `release` environment and Trusted Publishing with a skipped Build before them, npm provenance for tarballs of another run, the registry checks and the release assets on the reuse path, and the time saved.

## Decisions made

- Prepare hands on the artifact IDs, not only the run ID. If jobs of the dry run are run again and replace its artifacts, the live run fails instead of publishing other tarballs.
- A dry run is told from a live run by its jobs: Dry run passed and Publish was skipped. The newest one that still has all artifacts is taken.
- The dist-tag of the dry run is not compared, because the tarballs do not hold it.
- A live run that finds no dry run says so in a notice and continues without asking.
