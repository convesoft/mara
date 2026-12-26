---
title: Report the failures that the coverage workflow and its scripts pass over
status: done
type: bug
tags:
  - slop-audit
related:
  - mara-10vndt
created_at: 2026-12-26T11:00:56Z
closed_at: 2026-12-26T11:02:23Z
---

## Goal

The coverage workflow and its two scripts state each rule once and report three failures that they passed over. A healthy run does what it did before.

## Context

Unit `coverage:build-ci` of the cleanup: findings `build-ci-02/f2`, `f3`, `f4`, `f8` and `f9`. No pull request runs `coverage.yml`, so its edits need proof without a run. The case of `mara-10vndt` must stay caught. The page Distribution states when a refresh counts as done and when it publishes. No Mara item does.

## Tasks

- [x] The save steps of `coverage.yml` reuse the paths, keys and condition of the restore steps (f2).
- [x] One script decides whether a failed refresh only had nothing to store, for the workflow and the local refresh (f3).
- [x] The publish step fails when Git cannot compare the commit with `main` (f4).
- [x] The selection check prints why nextest cannot list the suite (f8).
- [x] The local refresh ends with the error of Git when Git cannot tell whether the checkout is clean (f9).

## Summary of Changes

- **f2.** The save steps of `coverage.yml` take the baseline paths, the two identical `with` blocks and the condition from YAML anchors. The key that publishes a baseline stays its own.
- **f3.** `scripts/coverage-baseline-kept.sh` holds the one check that a failed refresh only had nothing to store. The Collect coverage step and `scripts/refresh-coverage-baseline.sh` load it before they collect. The refresh script loads it first, because its worktree can be removed or switched while it waits for the lock or collects. The two copies were equal in behavior.
- **f4.** The publish step fails with the status of `git diff` when that is above 1. Before, it printed that `main` holds other code and ended green.
- **f8.** `scripts/check-coverage-selection.sh` prints what cargo-nextest reported when it cannot list the suite. Before, it ended with status 101 and no reason. It now ends with status 1, as its other failures do.
- **f9.** `scripts/refresh-coverage-baseline.sh` ends with the error of Git when `git branch` fails, or `git status` on `main`. Before, a failed `git status` read as a clean tree, and the refresh pulled and collected.

These are the reported bugs `build-ci-02/b1`, `b4` and `b6`.

The ground is text of the page Distribution and no Mara item, so the tests have no marker. It says that a refresh "fails unless every test it ran passed", that it "publishes only while `main` holds the same code" and that the local script refreshes "only if the main checkout is on a clean `main`".

### Proof

- `pnpm run checks:fast --skip-nx-cache` passes. nextest ran 1,095 tests before and after, and Vitest 253 before and 267 after. The 14 new tests are in `packages/mara-npm/tests/coverage-baseline.test.ts`, and every earlier Vitest test passes under the same name.
- On the scripts and workflow of `main` the two new tests for f4 and f9 fail and the other 12 pass.
- The case of `mara-10vndt`: a refresh with one failed test and both refusal messages ends with status 1 and records no refresh.
- `coverage.yml` was not run. The parsed YAML before and after differs only in the `run` of Collect coverage and of Decide whether to publish. The old and the new Collect step gave the same status, outputs, calls and log for nine cases in a disposable directory with stand-ins for pnpm and rustup. The tests run the publish step in a disposable repository.
- actionlint 1.7.12 with ShellCheck 0.11.0 reports nothing in the workflow.
- The selection check ran whole, old and new, with stand-ins for Cargo and pnpm. A healthy run prints the same apart from its times. A failed listing now prints the error. No test stays for f8, because the script needs a baseline and builds.
- `verification-changes` and `test-changes` report only their `complete` row.

### Ruled out

- `cache-primary-key` for the keys of the save steps. The anchors keep the evaluated text the same and also cover the paths.
