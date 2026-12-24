---
title: Exercise the live grammar catalog in the release dry run
status: done
type: task
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
closed_at: 2026-12-24T22:02:37Z
---

A catalog URL or pin can break even while local fixtures pass. The ignored test adds_each_catalog_language_from_its_real_repository in crates/mara/tests/code/add.rs checks real downloads and marker ownership. Earlier releases ran it by hand. See mara-a4m588.

Mara items are ADR-DISPATCHED-RELEASE, REQ-CODE-MARKER-LINKS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

- [x] Run the existing check on the release candidate during the dry run in .github/workflows/release.yml. Keep these network fetches out of ordinary local and pull request tests.
- [x] Verify the check actually runs, downloads each catalog entry with its pins, and resolves its sample marker. Make a missing check or failed fetch visible and prevent a successful dry run.
- [x] Extend the release workflow tests to catch omission or bypass. Preserve the existing publication and approval rules. Do not publish, tag or dispatch a live release.

## Summary of Changes

The Dry run job of `.github/workflows/release.yml` ends with a step that runs `add::adds_each_catalog_language_from_its_real_repository` in a release build, which has no catalog override. Publish still needs a successful Dry run, from its own run or from an earlier one on the same commit. The test stays ignored, so local and pull request tests fetch nothing.

`packages/mara-npm/tests/workflow.test.ts` compares the whole step with its expected text, refuses `continue-on-error` in the job and requires the test to stay ignored under that name. `add.rs` is now an input of the npm test task. The dry run section of `docs/distribution.mara.md` names the check.

Verified on omahawk with the exact command of the step, pinned to four CPUs with no earlier release build.

- All 12 catalog languages were fetched from their real repositories and passed: 1 test passed, 104 skipped. The build took 76 s and the test 21 s. The job has a limit of 20 minutes.
- With a test name that matches nothing, the command exits 4 with `no tests to run`.
- In a network namespace without a connection, it exits 100 with `fetch-failed` and the URL of the first grammar.

The step has not run on GitHub yet. The next dry run is its first. Nothing was published, tagged or dispatched.

Mara items: ADR-DISPATCHED-RELEASE, REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD. None changed.
