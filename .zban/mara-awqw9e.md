---
title: Steps of the release workflow can be switched off without a failing test
status: todo
type: bug
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

`if: false` on any of these 15 steps of `.github/workflows/release.yml` leaves every test of `mara-npm` green. The tests check the other steps, or refuse an `if` on any step of a job before Publish except Prepare.

By the scripts, a run would stay green without the work of these three, so they matter most:

- Tag: attaching the tarballs and `SHA256SUMS` to the GitHub release (line 417)
- Registry check: `npx @convesoft/mara@<version> --version` (353)
- Registry check: checking every package's dist-tags (368)

Without these two a later step should fail, but only after the release has started:

- Publish: publishing the packages (325). Registry check then finds no such version.
- Publish: uploading the recorded dist-tags (315). Registry check then finds no such artifact, and the packages are already published.

The others prepare a job, and a later step should fail without them:

- Prepare: checkout (60), Rust toolchain (63) and Node (64)
- Publish: checkout (283) and Node (289)
- Registry check: checkout (346), setup (350) and the download of the recorded dist-tags (363)
- Tag: checkout (398) and setup (404)

Checked: reproduced at `40e41cec` in a scratch clone. Each step in turn got `if: false`, and all 279 Vitest cases passed for each of the 15. What a release would then do is read from the workflow and its scripts, not run.

- [ ] `packages/mara-npm/tests/workflow.test.ts` fails when one of the first five steps is switched off, changed or removed
- [ ] It fails when one of the other ten has an `if` or `continue-on-error`
