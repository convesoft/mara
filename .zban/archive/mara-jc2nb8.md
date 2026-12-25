---
title: Revisit how affected test selection runs locally and in CI
status: done
type: task
tags:
  - maintainer
related:
  - mara-vxeweg
discovered_from: mara-6j54k0
created_at: 2026-12-24T11:04:36Z
closed_at: 2026-12-25T12:36:18Z
---

Goal: one way of selecting tests for a change that the maintainer is content with, locally and in CI, or a recorded decision to run full suites.

The decisions here are the maintainer's: they reopen the accepted ADR-NX-RUST-TASKS, which keeps the CLI tests on path-based selection because coverage misses work in child processes.

Context: selection has two halves today. nx-rust selects by cargo-affected's coverage under the `ci-affected` nextest profile, which leaves out the CLI integration tests of `mara`. `.github/scripts/integration-scope.sh` then picks those suites by changed path. Locally there is no baseline, so every run takes the full suite (92 s).

Findings on 2026-12-24 (mara-6j54k0), cargo-affected 0.4.1, nextest 0.9.152, @convesoft/nx-rust 1.0.0-rc.3, default nextest profile:
- `nx run cargo-workspace:coverage-baseline --fullCollect` fails. 156 CLI integration tests had failed when the run died: `mara::code` 95, `mara::authoring` 21, `mara::daemon` 15, `mara::fix` 10, `mara::convert` 10, `mara::facts` 5. mara-vxeweg found the causes on 2026-11-22 and they still hold: tests start `mara` with `env_clear()`, so the instrumented binary writes profiles into the test project; and `mara` does not find Soufflé under `target/affected/build/`.
- The failing assertions print whole project trees. 1.86 GB of output in about 100 s ended the Nx process at Node's 2 GB heap. `target/` grew from 13 GB to 22 GB.
- Upstream: max-sixty/cargo-affected#179 (coverage of Cargo-built executables that tests spawn) was fixed by #183 on 2026-12-03, and no release since 0.4.1 contains it. #181 (coverage of forcibly terminated subprocesses) was declined on 2026-12-08, so tests that kill a daemon stay outside coverage upstream.

- [x] Decide the source of cargo-affected: wait for a release with #183, pin a commit, or fork it to add what upstream declined
- [x] With a build that has #183 and the two workarounds of mara-vxeweg (forward `LLVM_PROFILE_FILE` past `env_clear()`, link Soufflé into `target/affected/build/`), measure how many CLI integration tests are selected for one edit in `crates/mara-engine/src` and one in `crates/mara/src/cli`, against the full 92 s run
- [x] A rule for the tests that coverage cannot select. Two rules: mara-615ax3 added the one for the host tests, and mara-fy3pm1 the one for eight tests that end `mara` by a signal and still hold coverage of their other processes. Only a test with no coverage at all is reported as new and selected on every run
- [x] Change the cleanup in `crates/mara/tests/support/daemons.rs` to SIGTERM with a SIGKILL fallback, so that a daemon a test leaves running writes its profile
- [x] Decide what replaces the path rules of `integration-scope.sh`, if coverage can select the CLI suites
- [x] File the issues that make collection pass on this repository: mara-4s2591 (collection under the default profile) and mara-615ax3 (rule for the host tests)
- [x] If selection stays, give worktrees a baseline (mara-m69fdh: copied from the main checkout, which the merging agent refreshes)
- [x] Record the outcome in ADR-NX-RUST-TASKS or ADR-CI-CHECKS, and register `test:affected` or state why not (ADR-NX-RUST-TASKS amended in mara-fy3pm1, `test:affected` registered in mara-m69fdh)
- [x] Confirm in the `hosts` job of the next pull request that changes `mara` or `mara-engine` code that CI selects from the restored coverage baseline

Findings on 2026-12-24 (this issue), cargo-affected at upstream commit c21ef98 (the maintainer chose a pinned commit), nextest 0.9.152, @convesoft/nx-rust 1.0.0-rc.3, 32 threads, 14 GB of memory:

- Collection passes with three changes: tests forward `LLVM_PROFILE_FILE` past `env_clear()`; a link `target/affected/build/souffle-2.5 -> ../../souffle-2.5`; and a nextest profile `coverage` that leaves out `mara::hosts`, whose tests need the Node addon and browser bundle that the instrumented build directory lacks.
- Memory: at the default 32 test threads systemd-oomd stopped the run after 128 s (7.1 GB of memory, 24.8 GB of swap, 827 processes, 6.5 GB of raw profiles). With `NEXTEST_TEST_THREADS=8` it passed in 344 s with 7.1 GB of memory and 1 GB of swap: 1,052 tests, 600,894 ranges, 9.1 GB under `target/affected`. cargo-affected instruments every crate through `RUSTFLAGS`, dependencies included. The run built with debug info; the nightly workflow does not.
- Six tests have no coverage because their profiles are unreadable: five that interrupt `mara` on purpose, and `daemon::modes_hold_whatever_the_umask_and_a_lock_of_another_mode_is_refused`, for which `llvm-profdata` crashed. cargo-affected reports them as new and selects them on every run, so the rule of the task below may be unnecessary.
- `cargo affected status` for a one-line edit: `mara-engine/src/relink.rs` (`rename`) selects 40 of 1,046 tests; `mara/src/cli/convert.rs` 35; `mara/src/cli/read.rs` (`search`) 49; `mara-engine/src/document.rs` (`DocumentKey::new`) 623.
- Through `pnpm nx affected -t test` there is no gain yet. nx-rust adds every integration test of `mara` to cargo-affected's selection "because [the file] changed, which is an input of mara, whose binary its tests can start", and runs all tests of `docs-checks`, `mara-in-process`, `mara-node` and `mara-wasm` for the same reason: 691 tests of `mara` for the `convert.rs` and `relink.rs` edits. nx-rust also treats `NEXTEST_TEST_THREADS` as part of the baseline's context, so a baseline collected at 8 threads is used only by runs at 8 threads, which took 185 to 189 s against 81 to 87 s for the full suite at 32.
- What remains before selection can pay off: release nx-rust with its three changes, turn the options on here, measure again through Nx, then decide. The nx-rust changes, the Soufflé link and the host tests' selection each have an owner (below).

More findings on 2026-12-24:

- The 7.1 GB memory peak of every collection is Berth's `memory_high` of 7,316 MB for the command, not what the run needs: what exceeds it goes to swap. Swap peaks were 24.8 GB at 32 threads and 3.7, 1.0 and 2.1 GB in three runs at 8 threads.
- Debug info is not needed. A collection with `CARGO_PROFILE_DEV_DEBUG=0` at 8 threads stored 600,892 ranges for the same 1,046 tests (600,894 with debug info). The instrumented `mara` shrank from 396 MB to 120 MB. Time and memory did not improve: 366 s against 344 s, and 2.1 GB of swap against 1.0 GB.
- Dependencies hold most of the instrumentation. A `mara` built with coverage on workspace crates only (`RUSTC_WORKSPACE_WRAPPER` adding `-C instrument-coverage`, no debug info) has 74 KB of counters against 1,373 KB in cargo-affected's build, and is 92 MB against 120 MB. One `mara project validate` on this repository wrote a 375 KB profile in 5.0 s, against 7.9 MB in 9.5 s; an uninstrumented build takes 5.4 s. cargo-affected instruments every crate through `RUSTFLAGS` and has no setting for this.
- Filed in convesoft/nx-rust: nxr-fx8mkg (coverage selects the tests of a crate whose binary tests can start) and nxr-za2amk (a baseline collected with another `NEXTEST_TEST_THREADS` is usable).

Workspace-only coverage, measured on 2026-12-24 with a `RUSTC_WRAPPER` script that removes `-C instrument-coverage` for every crate whose manifest is outside the workspace (cargo-affected unchanged, instrumented build made from scratch, debug info on):

- At 8 test threads: tests 168 s against 324 to 326 s with every crate instrumented, 17 min of CPU against 60, a swap peak of 10 MB against 1.0 to 3.7 GB, and at most 67 MB of raw profiles on disk (sampled every 15 s).
- At the default 32 test threads it passes: tests 63 s, the collection 73 s, a swap peak of 17 MB, at most 281 MB of raw profiles (sampled every 5 s). With every crate instrumented the same run was stopped by systemd-oomd.
- The four one-line edits select the same tests from both baselines, name by name: 40, 623, 35 and 49.
- It stores 482,960 ranges against 600,889. Of the 117,942 ranges that only the full baseline has, all but 6 are in code that dependencies' build scripts generate under `target/affected/build/debug/build/` (cranelift), which no change in this repository can touch. The 6 others, and 13 that only the workspace-only baseline has, are in `crates/mara/src/watch.rs` and `inputs.rs` for tests of the daemon and of grammars; two workspace-only collections at 8 and 32 threads differ from each other by as many.
- nx-rust records `RUSTC_WRAPPER` in the baseline's context, so a baseline collected with the wrapper is used only by test runs that set the same variable. A lasting form is cargo-affected instrumenting workspace crates only (through `RUSTC_WORKSPACE_WRAPPER`, behind a setting), or an option of nx-rust's `coverage-baseline`.

A fix for cargo-affected to weigh in the fork decision (2026-12-24): make the profile files of its staging directory readable before it calls `llvm-profdata merge`.

- `daemon::modes_hold_whatever_the_umask_and_a_lock_of_another_mode_is_refused` starts `mara` under `umask 0777`, so that child creates its profile with mode 000. `llvm-profdata merge` of Rust 1.100.0 aborts on a file it cannot open ("PLEASE submit a bug report", exit 132, in `loadInput` and `InstrProfError::take`) instead of reporting the permission error, and cargo-affected skips the test.
- Reproduced outside a collection with the instrumented `mara`: `mara daemon start` under `umask 777` wrote a 7.9 MB profile of mode 000. Merging that file alone crashes; merging a profile of mode 644 succeeds; after `chmod 644` both merge. The content is intact, so with the fix the test gets its full coverage.
- Without it the test has no coverage and runs on every selection. A workaround in the test would be a profile path of `/dev/null` for that one child, untried. The abort is a bug in LLVM's tool that could be reported there; a fix there would only turn the crash into a clean error.
- Of the five other tests without coverage, `convert::stops::stopped_by_the_file_size_limit_at_each_file_then_rerun` is named for a file size limit, which would leave an empty profile, and the other four are named for interrupting `mara`. Those causes are read from the names, not from the tests.

State on 2026-12-24 after the follow-up issues:

- Copied binaries are followed. `daemon::each_build_has_its_own_daemon`, which runs only copies of `mara`, stored 125 ranges in 14 files of `crates/mara/src`, the same as the control `sigterm_ends_the_daemon_and_removes_its_socket`, which runs the original.
- nx-rust is shipping three changes. convesoft/nx-rust#164 adds the option `executableCoverage` on `coverage-baseline`, off by default (nxr-fx8mkg). #163 leaves `NEXTEST_TEST_THREADS` and `NEXTEST_RETRIES` out of the baseline's context (nxr-za2amk). nxr-9bhdmb adds `skipDependencyCoverage`, which skips registry and git dependencies only and keeps those that depend on a local crate; it is narrower than the wrapper measured here and is not measured on Mara.
- With `executableCoverage`, `docs-checks`, `mara-in-process`, `mara-node` and `mara-wasm` still run all their tests when `mara` changes.
- After a change of the mise pin the baseline needs `--fullCollect`, because a version manager's shim hides the changed tool.
- nx-rust runs every test of a crate while `Cargo.toml` differs from the baseline's commit, so a new or changed rule takes effect in affected runs after the next collection.
- The nightly builds the pinned commit, still collects under `ci-affected`, and after mara-4s2591 runs `coverage-baseline` with `--excludeTaskDependencies`. If coverage is to select the CLI and host suites in CI, that flag goes and the job needs the Emscripten setup that the `hosts` job of `checks.yml` has.

Input for the task on `integration-scope.sh`, not the decision. The maintainer asked whether the script can be dropped; the answer given was no, only shortened:

- Coverage could take over the lines that map a changed path to CLI suites: a shared helper to its suites, `crates/mara/tests/<suite>/` to that suite, and the rest of `crates/mara/` and `crates/mara-engine/` to the `affected` scope. The host suite would come from the rule of mara-615ax3.
- Job gating stays, because it happens before any test is selected: the `validate` scope for changes under `docs/` and `.zban/` only; `release` (optimized and performance tests); `wasm` (the `wasm32` checks); `browser` (browser and Emscripten setup); the `packages` and `node` scopes, whose Vitest suites coverage does not know; and the fallback to `full`.
- Not checked: how `checks.yml` consumes each output of the script. Check that before removing anything.
- A trade-off: the path rules are deterministic, while coverage needs a current nightly baseline. Without one nx-rust runs full suites, which is safe but slower than today's path-based subset.

Measured with nx-rust 1.0.0-rc.5 and both options on (2026-12-24, mara-fy3pm1, which holds the table):

- A full collection takes 109 s at the default 32 test threads with 25 min of CPU and no swap, against 391 to 433 s at 8 threads before.
- An affected run through Nx for a one-line edit takes 41 to 47 s for three narrow edits (45 to 59 tests of `mara`, the 10 host tests among them) and 88 s for an edit to `DocumentKey::new`, which 571 tests reach. Each includes the rebuild of the edited crate. The full suite takes 81 to 87 s with warm builds.
- So selection now pays off for narrow edits, roughly halves the wait, and costs nothing for wide ones. The host tests are about half of a narrow run's test time.
- Still the maintainer's: whether coverage replaces the CLI-suite path rules of `integration-scope.sh`, whether the nightly collects the CLI and host suites, how worktrees get a baseline, and the registration of `test:affected`.

## Summary of Changes

- Decided by the maintainer on 2026-12-25: nothing replaces the path rules of `integration-scope.sh`. They stay, because they also decide which jobs run. ADR-NX-RUST-TASKS already says so for a change confined to a CLI suite, the packages or the Node addon, so it is unchanged.
- CI selects from the restored coverage baseline. Since #285 a push to `main` refreshes it as well as the nightly run, and this one came from the push run 51761449781. In run 51764355739 of pull request #290, which changed `crates/mara/src/cli/code/catalog.rs`, the x64 hosts job had the scope `affected`, restored the baseline of `d37143bc` and ran 26 tests of `mara` that cargo-affected selected. The arm64 log was not read.

The other tasks landed in mara-4s2591, mara-615ax3, mara-fy3pm1 and mara-m69fdh. Ruled out: dropping the script, since it gates jobs before any test is selected.

Proof: `gh run view --job 160026681589 --log | grep -E "Cache restored from key: affected|cargo-affected selected"` prints the restored key, which ends in 51761449781-1, and the 26 selected tests.
