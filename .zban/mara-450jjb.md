---
title: Publish the packages that the dry run built
status: in-progress
type: feature
related:
  - mara-cbnenv
created_at: 2026-12-22T20:59:25Z
---

A live run of `.github/workflows/release.yml` builds, packs and verifies again what the dry run on the same commit already verified. For 0.4.0 that took about 14 of 18 minutes, without the wait for approval (live run 49821998434, dry run 49812096129). Let the live run publish the tarballs of the dry run when both have the same commit. This is for a release after 0.4.1-rc.1.

Follow ADR-DISPATCHED-RELEASE and `docs/distribution.mara.md#release-workflow`. The maintainer decided on 2026-12-22:

- The dry run and the live run stay two separate dispatches on `main`. A dry run still cannot publish.
- On the commit of a successful dry run, the live run reuses its tarballs.
- When `main` has moved since the dry run, the live run is a full run on the new commit: it packs, builds, verifies and runs the npm dry run and the notes preview before it publishes.

The checksums lie beside the tarballs in the artifacts, so they prove nothing about the run that made them. Trust comes from checking that run first.

## Tasks

- [ ] In Prepare of a live run, look for the dry run through the GitHub API: a successful manual dispatch of `release.yml` on `main`, with the commit of the live run, whose Dry run job passed. Print its link and whether the run reuses it or is full, because npm provenance links only to the publishing run
- [ ] With such a dry run, skip Pack dispatcher and Build. Publish and Tag download its artifacts, with `actions: read` and no wider permission, and keep the checks of `release-tarballs.sh collect`
- [ ] Without one, or when its artifacts are missing or expired (GitHub keeps them for 90 days), do the full run. Publish waits for its Dry run job too. A failed lookup stops the run and never reads as absence
- [ ] Keep the choice when failed jobs are rerun, so that a partial publication continues with the same tarballs
- [ ] Test reuse, and a full run after another commit, branch or workflow, a failed run, an earlier live run and missing artifacts, with the loopback GitHub server of `packages/mara-npm/tests`
- [ ] Update ADR-DISPATCHED-RELEASE and `docs/distribution.mara.md#release-workflow`. A dry run on the published commit is then no longer required beforehand. CI and the wall time on omahawk still are
- [ ] Rehearse on GitHub as far as possible without publishing, and record what only the next release can show

## Rejected

- One run that waits for approval between the dry run and publication. Approval would be the only step before publication, and a waiting run holds up later runs of the ref.
- Release branches or a commit input, so that both runs keep their commit while `main` moves. Checking out an older commit from `main` gives npm provenance the wrong commit. A branch gives the right one but needs a wider branch policy and its own protection.
