---
title: Refresh the CI coverage baseline after each merge
status: done
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T23:20:52Z
closed_at: 2026-12-25T09:46:33Z
---

Goal: a pull request selects its tests against a baseline at most a merge or two behind `main`, and the refresh after a merge costs little more than its tests.

Context: the baseline was collected once a night. Pull request #279 restored the baseline of `38fa1d6` and ran 717 tests of `mara` (644 s on x64, 372 s on arm), because merges since that commit had changed `Cargo.toml`, a `.ts` test file and a test file without coverage. Selection compares against the baseline's oldest collection, not against the pull request's base. The maintainer decided on 2026-12-25: refresh after each merge without `--fullCollect`, so that nx-rust chooses between a diff collection and a full one, and cache the tool and the instrumented builds.

Known limit, measured on 2026-12-24 with nx-rust 1.0.0-rc.7: a diff collection re-anchors only the tests it re-runs (764 of 1,076 here), and the test mode then names two commits, `affected:38fa1d6…,5a8f61d…`. A merge that changes a file coverage cannot follow keeps affected runs on the whole crate until a full collection. nx-rust chose the diff collection in that case; reported to convesoft/nx-rust on 2026-12-25. Until a release fixes it, the nightly run clears such a merge.

- [x] `coverage.yml` runs on pushes to `main` without `--fullCollect`, restores the newest baseline, and accepts cargo-affected's refusal to store nothing as the local script does
- [x] The tool is cached by its pinned commit and the instrumented builds by lockfile and toolchain
- [x] `checks.yml` restores the newest baseline of the base commit, then the newest of any
- [x] `docs/distribution.mara.md` describes the refresh and its limit
- [x] A refresh started by hand from the branch passes on both architectures, with its duration recorded here
- [x] After the merge, the push run publishes a baseline
- [x] A pull request with the scope `affected` restores that baseline and selects single tests of `mara`
- [x] When an nx-rust release collects in full where a diff collection cannot restore selection, upgrade and remove the limit from the docs
- [x] With that release, a refresh started by hand on a runner runs only the tests it plans

Runs started by hand from the branch on 2026-12-24, both with `full=false` and both green:

- Run 51685692347 (first head, baseline of `38fa1d6`, 16 commits behind): cargo-affected planned 708 tests, nextest ran 1,016. The collect step took 11 min on x64 and 6.7 min on arm, of which the tests were 507 s and 296 s, the workspace build 82 s and 50 s, and building cargo-affected 63 s and 35 s.
- Run 51687622743 (second head, baseline of the run above, one commit later): cargo-affected planned 6 tests, nextest again ran 1,016. The collect step took 13.8 min on x64 and 9.2 min on arm. Many tests were skipped with "reading function map … No such file or directory", and 264 tests were stored. The oldest collection was still reported as 17 commits behind. cargo-affected came from its cache. The builds of the dependencies were 891 to 915 MB per architecture after `cargo clean --workspace`, 1.5 to 1.6 GB before.
- So a refresh on a runner runs every test, takes longer than the nightly full collection (about 9.5 min), and may store an incomplete baseline. Locally the same target runs only the planned tests. The known differences are the `ci-affected` nextest profile and that the runner restores only the database and its record. Sent to the nx-rust thread on 2026-12-25.
- The baselines of these runs are in the branch's cache scope, so no pull request restores them.

The maintainer decided on 2026-12-25 to leave the pull request (#285) open and unmerged until nx-rust has an answer. An independent review of the first head found two defects, fixed in the second: the collect step ran without `pipefail`, so a failed collection would have been published, and the build cache named `target/affected/build` where the builds are in `target/affected/build-local`. The second head has not been reviewed.

nx-rust 1.0.0-rc.8, released on 2026-12-25, answers both problems, so the branch upgrades to it and the docs no longer state the limit:

- nx-rust #171: the baseline target collects every test where a diff collection would leave whole crates to run, and names the files.
- nx-rust #173: under a named profile the planned tests reach `collect --diff` as a filter, so the `default-filter` of `ci-affected` no longer replaces the selection. This was the cause of the runs above that ran every test.
- nx-rust #172: a change of comment lines alone in the root `Cargo.toml` does not widen a run.
- nx-rust #175: a deleted integration test file no longer fails the affected test tasks.

`pnpm run checks:fast` exits 0 with rc.8.

Run 51754206249, started by hand on the rc.8 head `2612256` with `full=false`, green on both architectures. It restored the incomplete baseline of the earlier branch runs, and nx-rust chose a collection of every test by itself: "because cargo affected collect --diff leaves affected runs taking all tests of docs-checks, mara and mara-in-process", naming `programs.test.ts`, `performance/lean.rs`, `relink/interrupted.rs` "and 1 more". It ran 1,016 tests and stored 1,010 at one commit. The collect step took 10.4 min on x64 and 6.2 min on arm. On x64 one test was skipped because `llvm-profdata merge` crashed.

Run 51755920906, started by hand one commit later (`62d8a13`, which changes only this issue), green on both architectures. It restored the baseline of the run above and nx-rust chose the diff collection: "whose oldest collection is 1 commit behind HEAD". cargo-affected planned 6 tests, the ones whose `mara` is stopped on purpose, and nextest ran those 6 in 8 s with 1,011 skipped, where rc.7 ran 1,016. They yielded no coverage, cargo-affected refused to store nothing, and the step reported "nothing new to store; the baseline is kept" and saved no new cache entry. The collect step took 75 s on x64 and 116 s on arm.

Not checked on a runner: a refresh after a change to Rust code that re-collects and stores some tests, and the push trigger itself, which only runs on `main`.

An independent review of head `9045d03` (2026-12-25) found four defects, fixed in the next head:

- A collection of every test that nx-rust chose, or that followed a lost baseline, was published without the selection check, as run 51754206249 showed. The check now runs after every collection of every test.
- An older run that published last became the newest baseline, and the rerun of an old refresh could cancel a newer one. A refresh now publishes only while its commit is the tip of `main`, and a rerun has its own concurrency group. The nightly and hand-started runs always publish.
- The kept path accepted cargo-affected's two messages even when a selected test had failed, because the pinned cargo-affected reports empty coverage before nextest's exit status. It now also needs nextest's summary to count as many passed tests as tests run. The local script has the same gap, filed as `mara-10vndt`.
- The docs promised a baseline at most a merge or two old. They now describe what delays it.

The review could not verify on a runner: that a pull request restores what a push run saved, and a refresh that re-collects and stores some tests.

Merged as `d37143b` (pull request #285) on 2026-12-25. The merge started run 51761449781 by itself, green on both architectures:

- It restored the baseline of `38fa1d6` from 2026-12-24, the newest on `main`.
- nx-rust chose a collection of every test, naming `programs.test.ts` and others. 1,016 tests ran and 1,010 were stored at `d37143b`. The collect step took 15.5 min on x64 (tests 677 s) and 9.7 min on arm.
- The selection check ran after that collection and passed: an edit of `crates/mara-engine/src/relink.rs` ran 52 cases, the 18 expected among them, and `mara-in-process` ran its 51 cases with an incompatible baseline and with none. It took 3.5 min on x64 and 2.7 min on arm.
- It published `affected-v2-<arch>-d37143b…-51761449781-1` on both architectures, the builds of the dependencies (about 240 MB each) and cargo-affected.

A scheduled run of the old workflow (51761150410, at `4a17f6d` with nx-rust 1.0.0-rc.7) had started two minutes before the merge. The maintainer asked whether to cancel it, and the agent cancelled it before it published, so it saved nothing.

Still open: pull request #289 was the first after the merge, but it changes `AGENTS.md`, which gives the scope `full`, so its Hosts job restored no baseline. The first pull request with the scope `affected` shows the rest.

Not seen on a runner yet: a refresh that re-collects and stores some tests after a change to Rust code.

Pull request #290 (`crates/mara/src/cli/code/catalog.rs` and issue files, base `d37143b`) showed the rest in CI run 51764355739. Its Hosts jobs had the scope `affected`, restored `affected-v2-<arch>-d37143b…-51761449781-1`, and every Rust task ran in test mode `affected:d37143b…` with one commit. `mara:test` ran 26 selected tests in about 50 s with 412 skipped, and the Hosts job took 194 s on x64 and 185 s on arm. Pull request #279 had run 717 tests of `mara` in 644 s on x64.

Its merge (`32b72d2`) started run 51764814895, the first refresh after a change to Rust code, green on both architectures. nx-rust chose the diff collection, one commit behind. cargo-affected planned 8 tests (1 affected, 7 new), nextest ran those 8 in 8 s with 1,010 skipped, and 2 tests with 48 ranges were stored. The collect step took 112 s on x64 and 162 s on arm. The selection check was skipped, as it should be after a diff collection, and the baseline of `32b72d2` was published on both architectures.

## Summary of Changes

- `.github/workflows/coverage.yml` refreshes the baseline after each push to `main`, lets nx-rust choose between a diff and a full collection, caches cargo-affected and the builds of the dependencies, runs the selection check after every collection of every test, publishes a refresh only while its commit is the tip of `main`, and keeps a baseline that stored nothing only if every test passed.
- `.github/workflows/checks.yml` restores the newest baseline of the base commit, then the newest of any.
- `@convesoft/nx-rust` is at 1.0.0-rc.8, and `docs/distribution.mara.md` describes the refresh.

Proof: runs 51761449781 (full collection, selection check, publication), 51764355739 (a pull request restores and selects 26 tests) and 51764814895 (diff collection that stores 2 tests), read with `gh run view <id> --log`. `pnpm run checks:fast` exited 0 on the head with rc.8, and an independent review approved head `7264703`.

Ruled out: a collection of every test after each merge, which the maintainer declined in favour of nx-rust's choice; an option to pass a filter to the collection, which nx-rust replaced by passing the planned tests itself; and removing the `default-filter` of `ci-affected`, which rc.8 made unnecessary.

Left to other issues: `mara-10vndt` (the local script accepts "stored nothing" after a failed test). Not examined: why the first full collection on x64 took 15.5 min against 10 min on the branch.
