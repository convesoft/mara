---
title: Check which tests run when coverage cannot see the code
status: done
type: task
priority: high
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
closed_at: 2026-12-24T21:32:54Z
---

A test that kills Mara can leave coverage only for the processes that survived. Host code also runs outside coverage. The path rules in Cargo.toml depend on test names. A rename can pass the full suite and leave a later pull request without the right checks.

Mara items are ADR-NX-RUST-TASKS and ADR-CI-CHECKS. See mara-fy3pm1, .github/workflows/coverage.yml and .github/workflows/checks.yml.

- [x] Add a repeatable check of the actual selection for a narrow production edit with a compatible baseline. Compare the selected and executed case identities with independent expectations for the affected hosts and signal interruptions. The audit found ten host and eight interruption tests.
- [x] Show that the check detects a missing rule match in a disposable copy. Verify that missing or incompatible coverage still runs the affected projects' full suites for the selected profile.
- [x] Keep full runs on main and the existing coverage tool. Keep instrumentation off the normal pull request path.

## Summary of Changes

- `scripts/check-coverage-selection.sh` edits `rename` in `crates/mara-engine/src/relink.rs` in a private clone and runs `nx affected -t test`. The executed cases must equal cargo-affected's selection and include the ten host and eight interruption tests, which the script lists by hand. It then runs `mara-in-process:test` with a baseline of another `TMPDIR` and with none, and expects the suite that nextest lists.
- The nightly coverage workflow runs the check before it publishes the baseline. Pull requests and full runs on `main` are unchanged.

Checked on 2026-12-24 under `ci-affected`, each copy with a baseline collected at its own commit (1,002 tests passed in each):

- The change: 52 cases ran, the 18 expected ones among them. Both fallbacks ran all 51 cases of `mara-in-process`. Exit 0.
- A disposable copy with `stop_reports_a_daemon_that_ends_before_it_answers` renamed to `..._ends_early`, also in the script's list, and without `crates/mara-engine/src/**` in the host rule: exit 1. The check named the renamed test and nine host tests. `library_parity` still ran, because coverage reaches it.
- `pnpm run checks:fast` exits 0. actionlint and shellcheck pass.

After review the check refuses a baseline that was not collected at HEAD. With an older one, commits since then also select tests, so a correct run could fail and a wrong rule could pass. It also accepts selected cases of `mara-in-process`, as long as the edit does not already run that whole suite. The runs above gave the same results with the final script, and a baseline nine commits old was refused before any test ran.

Limits: the nightly finds a wrong rule after the merge, not on the pull request. The check cannot find a new interruption test that nobody lists. The fallback runs cover one crate. The nightly job itself has not run with this step.

Tried: running the fallback with `nx affected` for a test edit of `mara-in-process`. Nx also counts `mara` as affected, so it ran that whole suite too.

Mara items: ADR-NX-RUST-TASKS and ADR-CI-CHECKS, both unchanged.
