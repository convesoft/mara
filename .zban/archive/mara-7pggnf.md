---
title: Install both pinned CI tools with one step
status: done
type: task
tags:
  - slop-audit
related:
  - mara-56m1gg
created_at: 2026-12-25T18:25:54Z
closed_at: 2026-12-25T18:40:24Z
---

## Goal

CI installs its pinned tools in one place, and every workflow behaves as it does today. Unit X18 of the audit cleanup, for ADR-CI-CHECKS.

## Context

- `.github/actions/setup/action.yml` installs cargo-nextest and cargo-hakari with two copies of the same script. They differ only in the tool, repository, version and checksums (build-ci-01/f2).
- `coverage.yml` runs `cargo-workspace:souffle` in a step of its own. The collection runs it again through `coverage-baseline` and `coverage-artifacts`, and no step between them needs Soufflé (build-ci-02/f1).
- mara-56m1gg is about the setup time of each job and names the same action. It measured both installs at 1.1 s together. This issue leaves that time and the work of that issue as they are.
- The audit also reports build-ci-02/f4, a masked failure in the step "Decide whether to publish" of `coverage.yml`. It is not part of this issue, and that step keeps its behavior.

## Tasks

- [x] Install both tools with one shell function in one step
- [x] Remove the separate Soufflé step of the coverage job and keep its cache restore
- [x] Pass the local checks and the comparison with the base

## Summary of Changes

- The setup action has one step, "Install cargo-nextest and cargo-hakari", with one shell function that both installs call. The pins, checksums, download addresses, install directories and their order on `PATH` are the same. The two old copies did not differ in behavior.
- The coverage job no longer runs `cargo-workspace:souffle` in a step of its own. It keeps the restore and its key. The collection builds and checks Soufflé through `coverage-artifacts`, as Nx resolves it.

Proof:

- I ran the old and the new steps side by side from the action files. For X64, the archives, binaries, printed versions and `PATH` lines are identical. For ARM64, cargo-nextest is identical up to its version check, which this X64 device cannot run. The arm64 jobs of the pull request cover the rest. An unknown architecture gives the same error, and a wrong checksum stops the new step before it extracts anything.
- `pnpm run checks:fast --skip-nx-cache` passes. It ran 779 and 287 nextest cases and 236 Vitest cases, the same as at the base, 892fbe5f.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,263 tests on both sides. No marker was lost or moved.

Ruled out:

- Pins in `env`, as before: one step would need six variables with a prefix for each tool, and the function would look them up by name.
- A script in `.github/scripts`: only this action would call it.

The coverage and nightly performance jobs show the change only on `main`, so their first runs there are still to be read. Items: ADR-CI-CHECKS, ADR-NX-RUST-TASKS, ADR-HAKARI-FEATURES. None of them changed.
