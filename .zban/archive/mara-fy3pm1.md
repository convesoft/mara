---
title: Upgrade nx-rust to 1.0.0-rc.5 and let coverage select mara's tests
status: done
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T15:54:12Z
closed_at: 2026-12-24T16:00:41Z
---

Goal: Mara uses `@convesoft/nx-rust` 1.0.0-rc.5 with the options that mara-jc2nb8 asked for turned on, and the effect on affected runs through Nx is measured.

Context: rc.5 holds `executableCoverage` (convesoft/nx-rust#164), `skipDependencyCoverage` (#165), a baseline that no longer depends on `NEXTEST_TEST_THREADS` (#163) and a JUnit report per configuration of a test target (#168). With rc.4, an edit to `mara` or `mara-engine` ran every integration test of `mara` in affected mode: 691 to 701 tests in 185 to 198 s at 8 threads, against 81 to 87 s for the full suite at 32.

- [x] Upgrade the plugin and the release-age exception
- [x] Turn on `executableCoverage` and `skipDependencyCoverage` on `coverage-baseline`
- [x] Collect a baseline at the default thread count and record time and memory
- [x] Measure `nx affected -t test` for the four edits of mara-jc2nb8 against the full run
- [x] Update AGENTS.md for whatever rc.5 changes in the reports or commands
- [x] Record the numbers in mara-jc2nb8

## Summary of Changes

- `@convesoft/nx-rust` is 1.0.0-rc.5, and the release-age exception names that version.
- `coverage-baseline` has `executableCoverage` and `skipDependencyCoverage` in the root `Cargo.toml`.
- AGENTS.md says where `mara:test:performance` writes its JUnit report since rc.5.

Measured on 2026-12-24 on a machine with 32 threads and 14 GB of memory, under Berth's `memory_high` of 7,316 MB, with cargo-affected at c21ef98 and the default thread count:

- Full collection from an empty `target/affected`: 109 s, 25 min of CPU, a swap peak under 1 MB, 1,062 tests passed, 491,728 ranges for 1,056 tests. With rc.4 it took 391 to 433 s at 8 threads with 71 min of CPU and 4.6 GB of swap, and was stopped for memory at 32.
- `pnpm nx affected -t test --skip-nx-cache` for a one-line edit, each including the rebuild of the edited crate and the 10 host tests that the rule adds:

| Edit | Tests of `mara` | Other crates | nextest time for `mara` | Whole command |
| --- | --- | --- | --- | --- |
| `mara-engine/src/relink.rs`, `rename` | 47 | 3 of mara-engine | 24 s | 47 s |
| `mara-engine/src/document.rs`, `DocumentKey::new` | 571 | 31 of mara-engine, 31 of mara-in-process | 65 s | 88 s |
| `mara/src/cli/convert.rs` | 45 | none | 20 s | 44 s |
| `mara/src/cli/read.rs`, `search` | 59 | none | 21 s | 41 s |

With rc.4 the same kind of edit ran 691 to 701 tests of `mara` in 185 to 198 s at 8 threads. The full suite, `pnpm run test`, takes 81 to 87 s with warm builds and no edit to rebuild.

Checks: `pnpm run checks:fast` exits 0.

Added after the review of the pushed head: a `mara` that a signal ends writes no coverage, and eight tests that end one so keep the coverage of their other processes, so they are not reported as new and an edit to the code they check would leave them out. They are the two of `programs::interrupt` and six of `daemon` that kill the daemon. A second rule in `Cargo.toml` selects them for a change under `crates/mara/src` or `crates/mara-engine/src`. With it and a new baseline (collected in 91 s), the edit to `relink.rs` ran 55 tests of `mara` in 47 s and the edit to `read.rs` 67 tests in 43 s, the eight among them.

The rule matches by test name, so a new test that ends `mara` by a signal has to be named to match or be added to it. Other tests of that kind (`code edits::stops_a_rename_at_each_code_file`, the stopped conversions, the interrupted fix and relinks) either have no coverage and are selected as new, or reach the same code again through a rerun.

Extended to CI at the maintainer's request (2026-12-24), with ADR-NX-RUST-TASKS amended to match:

- The nextest profile `ci-affected` now holds every test but the performance binary, and the nightly collects under it with the host setup, a manual trigger (`workflow_dispatch`) and the cache key `affected-v2`. The old filter lives on as `ci-units`.
- A pull request of scope `affected` selects its tests by coverage on the hosts job, then runs the debug performance binary whole. The native job runs only for scope `full`. The scopes `suites`, `packages`, `node` and `in-process` and `integration-scope.sh` are unchanged; `packages` and `node` run the other affected tests under `ci-units` without a baseline.
- Checked locally: a collection under `NEXTEST_PROFILE=ci-affected` passed 1,002 tests in 231 s, and an affected run under the same profile for an edit to `crates/mara/src/cli/read.rs` ran 63 tests of `mara` in 44 s, the 10 host tests among them and none of the performance binary. Both workflow files pass actionlint without its shell checker.
- Not checked: the nightly workflow and a pull request that uses its baseline, which only run after the merge. Until the nightly has run once, a pull request of scope `affected` runs the full suites of its projects on the hosts job.
