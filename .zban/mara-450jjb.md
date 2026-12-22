---
title: Publish the packages that the dry run built
status: todo
type: feature
related:
  - mara-cbnenv
created_at: 2026-12-22T20:59:25Z
---

A live run of `.github/workflows/release.yml` builds, packs and verifies again what the dry run on the same commit already verified. For 0.4.0 that took about 14 of 18 minutes, without the wait for approval (live run 49821998434, dry run 49812096129). Let the live run publish the tarballs of the dry run instead. The maintainer chose this on 2026-12-22 for a release after 0.4.1-rc.1.

Follow ADR-DISPATCHED-RELEASE and `docs/distribution.mara.md#release-workflow`. A dry run still cannot publish, and publication stays a separate dispatch. A live run requires the ID of its dry run, so that there is one way to publish and the rule of a passing dry run on the same commit is enforced.

The checksums lie beside the tarballs in the artifacts, so they prove nothing about the run that made them. Trust comes from checking that run first.

## Decide first

`main` can move between the two dispatches, as it did with #204 during the dry run of 0.4.1-rc.1. A live dispatch then starts on another commit, and the `release` environment accepts only `main`. npm provenance names the commit of the publishing run, so publishing the tarballs of an older commit would record the wrong source. Choose one:

- Refuse and require a new dry run. This is the simplest option and keeps provenance correct. `main` has to stay unchanged from the dry run to the live dispatch.
- Use one run: build, verify, dry-run, then wait for the approval of the `release` environment and publish the same artifacts. The run keeps its commit when `main` moves. Approval is then the only step before publication, and a waiting run holds up later runs of the ref.

## Tasks

- [ ] Settle the choice above with the maintainer and update ADR-DISPATCHED-RELEASE. The remaining tasks assume the first option
- [ ] Add an input for the dry run's ID. A live dispatch without it fails in Prepare, before anything is published
- [ ] Before any download, check through the GitHub API that the run is a successful manual dispatch of `release.yml` on `main`, was a dry run and has the commit of the live run
- [ ] Skip Pack dispatcher and Build in a live run. Publish and Tag download the artifacts of the dry run, with `actions: read` and no wider permission, and keep the checks of `release-tarballs.sh collect`
- [ ] Report expired or missing artifacts (GitHub keeps them for 90 days) with the advice to start a new dry run
- [ ] Print the link of the dry run in the live run, because npm provenance links only to the publishing run
- [ ] Keep the recovery of a partial publication by rerunning failed jobs
- [ ] Test acceptance and each refusal with the loopback GitHub server of `packages/mara-npm/tests`: another commit, branch or workflow, a failed run, a live run and missing artifacts
- [ ] Update `docs/distribution.mara.md#release-workflow`
- [ ] Rehearse on GitHub as far as possible without publishing, and record what only the next release can show
