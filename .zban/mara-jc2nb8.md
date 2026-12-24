---
title: Revisit how affected test selection runs locally and in CI
status: in-progress
type: task
tags:
  - maintainer
related:
  - mara-vxeweg
discovered_from: mara-6j54k0
created_at: 2026-12-24T11:04:36Z
---

Goal: one way of selecting tests for a change that the maintainer is content with, locally and in CI, or a recorded decision to run full suites.

The decisions here are the maintainer's: they reopen the accepted ADR-NX-RUST-TASKS, which keeps the CLI tests on path-based selection because coverage misses work in child processes.

Context: selection has two halves today. nx-rust selects by cargo-affected's coverage under the `ci-affected` nextest profile, which leaves out the CLI integration tests of `mara`. `.github/scripts/integration-scope.sh` then picks those suites by changed path. Locally there is no baseline, so every run takes the full suite (92 s).

Findings on 2026-12-24 (mara-6j54k0), cargo-affected 0.4.1, nextest 0.9.152, @convesoft/nx-rust 1.0.0-rc.3, default nextest profile:
- `nx run cargo-workspace:coverage-baseline --fullCollect` fails. 156 CLI integration tests had failed when the run died: `mara::code` 95, `mara::authoring` 21, `mara::daemon` 15, `mara::fix` 10, `mara::convert` 10, `mara::facts` 5. mara-vxeweg found the causes on 2026-11-22 and they still hold: tests start `mara` with `env_clear()`, so the instrumented binary writes profiles into the test project; and `mara` does not find Soufflé under `target/affected/build/`.
- The failing assertions print whole project trees. 1.86 GB of output in about 100 s ended the Nx process at Node's 2 GB heap. `target/` grew from 13 GB to 22 GB.
- Upstream: max-sixty/cargo-affected#179 (coverage of Cargo-built executables that tests spawn) was fixed by #183 on 2026-12-03, and no release since 0.4.1 contains it. #181 (coverage of forcibly terminated subprocesses) was declined on 2026-12-08, so tests that kill a daemon stay outside coverage upstream.

- [ ] Decide the source of cargo-affected: wait for a release with #183, pin a commit, or fork it to add what upstream declined
- [ ] With a build that has #183 and the two workarounds of mara-vxeweg (forward `LLVM_PROFILE_FILE` past `env_clear()`, link Soufflé into `target/affected/build/`), measure how many CLI integration tests are selected for one edit in `crates/mara-engine/src` and one in `crates/mara/src/cli`, against the full 92 s run
- [ ] For the tests that kill `mara` on purpose, add one `[[workspace.metadata.affected.rule]]` with globs over the sources they exercise, and confirm with a real change that its tests reach the selection nx-rust runs. cargo-affected 0.4.1 ignores `test()` predicates in a rule and selects whole binaries (max-sixty/cargo-affected#161, fixed and unreleased); nx-rust reads `selected_tests` and has no rule support of its own
- [ ] Change the cleanup in `crates/mara/tests/support/daemons.rs` to SIGTERM with a SIGKILL fallback, so that a daemon a test leaves running writes its profile
- [ ] Decide what replaces the path rules of `integration-scope.sh`, if coverage can select the CLI suites
- [ ] If selection stays, file the issues that make collection pass on this repository (the items of mara-vxeweg) and give worktrees a baseline
- [ ] Record the outcome in ADR-NX-RUST-TASKS or ADR-CI-CHECKS, and register `test:affected` or state why not
