---
title: Install both pinned CI tools with one step
status: in-progress
type: task
tags:
  - slop-audit
related:
  - mara-56m1gg
created_at: 2026-12-25T18:25:54Z
---

## Goal

CI installs its pinned tools in one place, and every workflow behaves as it does today. Unit X18 of the audit cleanup, for ADR-CI-CHECKS.

## Context

- `.github/actions/setup/action.yml` installs cargo-nextest and cargo-hakari with two copies of the same script. They differ only in the tool, repository, version and checksums (build-ci-01/f2).
- `coverage.yml` runs `cargo-workspace:souffle` in a step of its own. The collection runs it again through `coverage-baseline` and `coverage-artifacts`, and no step between them needs Soufflé (build-ci-02/f1).
- mara-56m1gg is about the setup time of each job and names the same action. It measured both installs at 1.1 s together. This issue leaves that time and the work of that issue as they are.
- The audit also reports build-ci-02/f4, a masked failure in the step "Decide whether to publish" of `coverage.yml`. It is not part of this issue, and that step keeps its behavior.

## Tasks

- [ ] Install both tools with one shell function in one step
- [ ] Remove the separate Soufflé step of the coverage job and keep its cache restore
- [ ] Pass the local checks and the comparison with the base
