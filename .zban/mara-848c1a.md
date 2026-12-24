---
title: Refresh the CI coverage baseline after each merge
status: in-progress
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T23:20:52Z
---

Goal: a pull request selects its tests against a baseline at most a merge or two behind `main`, and the refresh after a merge costs little more than its tests.

Context: the baseline was collected once a night. Pull request #279 restored the baseline of `38fa1d6` and ran 717 tests of `mara` (644 s on x64, 372 s on arm), because merges since that commit had changed `Cargo.toml`, a `.ts` test file and a test file without coverage. Selection compares against the baseline's oldest collection, not against the pull request's base. The maintainer decided on 2026-12-25: refresh after each merge without `--fullCollect`, so that nx-rust chooses between a diff collection and a full one, and cache the tool and the instrumented builds.

Known limit, measured on 2026-12-24 with nx-rust 1.0.0-rc.7: a diff collection re-anchors only the tests it re-runs (764 of 1,076 here), and the test mode then names two commits, `affected:38fa1d6…,5a8f61d…`. A merge that changes a file coverage cannot follow keeps affected runs on the whole crate until a full collection. nx-rust chose the diff collection in that case; reported to convesoft/nx-rust on 2026-12-25. Until a release fixes it, the nightly run clears such a merge.

- [x] `coverage.yml` runs on pushes to `main` without `--fullCollect`, restores the newest baseline, and accepts cargo-affected's refusal to store nothing as the local script does
- [x] The tool is cached by its pinned commit and the instrumented builds by lockfile and toolchain
- [x] `checks.yml` restores the newest baseline of the base commit, then the newest of any
- [x] `docs/distribution.mara.md` describes the refresh and its limit
- [ ] A refresh started by hand from the branch passes on both architectures, with its duration recorded here
- [ ] After the merge, the push run publishes a baseline and the next pull request restores it
- [ ] When an nx-rust release collects in full where a diff collection cannot restore selection, upgrade and remove the limit from the docs
