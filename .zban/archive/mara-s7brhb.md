---
title: Merge six duplications in the CI workflows and build scripts
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T10:58:54Z
closed_at: 2026-12-26T11:15:23Z
---

The slop audit found six rules or commands written twice in the CI workflows and build scripts. Each now has one place. Every job, check and script does what it did before.

- [x] `package.json`: `checks` runs `checks:fast` in place of a copy of its command (`config-01/f5`).
- [x] `integration-scope.sh`: `crates/mara/*` and `crates/mara-engine/*` share one arm (`build-ci-01/f3`).
- [x] `integration-scope.sh`: the arm `crates/*`, equal to the `*` arm below it, is gone (`build-ci-01/f4`).
- [x] `checks.yml`: the last step scans the tree once and judges the output it prints (`build-ci-01/f10`).
- [x] `ci.yml`: both required checks share the steps of `checks-x64` through an anchor (`build-ci-01/f11`).
- [x] `test-evidence.mjs`: the loop that copies the JUnit reports also lists them (`build-ci-03/f3`).

The names and `needs` of all jobs stay as they are, because branch protection names the two required checks (ADR-CI-CHECKS). No Mara item changes.

## Summary of Changes

All six duplications are gone. `packages/mara-npm/tests/ci-jobs.test.ts` reads `ci.yml` as text, so it now replaces an alias of a job's steps with the steps that its anchor names. No assertion changed.

## Proof

- `ci.yml`, parsed as YAML, is equal before and after: 16 jobs, the same names and `needs`. `checks.yml` differs only in the script of its last step.
- The old and the new `integration-scope.sh` gave the same status, output and variables for 496 changes: 31 paths that reach every arm, alone and in pairs.
- The last step of `checks.yml` gave the same status and output in a clean tree, a changed tree and outside a repository.
- With a stand-in for `nx`, the old and the new `checks` started the same four commands with the same `NX_RUST_TEST_MODE` and stopped at the same one when any of them failed. Berth still runs `pnpm run checks` alone.
- `pnpm run checks:fast` passes. The same 1,095 nextest and 253 Vitest cases ran before and after.
- A misspelled alias, a missing `needs` entry and a missing `success` each fail `ci-jobs.test.ts`.

Ruled out: parsing the YAML in `ci-jobs.test.ts`, because no package declares a YAML parser and the test's other rules read text.
