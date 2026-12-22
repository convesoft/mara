---
title: Select checks, risks, gaps and related implementations for changed paths in lean
status: done
type: feature
created_at: 2026-12-22T15:04:40Z
closed_at: 2026-12-22T15:38:04Z
---

Given repo-relative paths, a lean project can find affected contracts and the code and risks linked to them. Keep joins in the shipped Soufflé program and preserve the existing views and validation rules. The engineering template and runtime evidence gates are out of scope.

- [x] Specify REQ-LEAN-CHANGE-IMPACT, REQ-LEAN-AFFECTED-RISKS, REQ-LEAN-VERIFICATION-GAPS and ADR-LEAN-CHECK-FILES alongside REQ-LEAN-GROUNDING and REQ-LEAN-ENFORCEMENT in docs/project.mara.md.
- [x] Test affected-tests through project init, then ship all five views and synchronize Mara's configuration.
- [x] Document a batch query and verify scope, waivers, incomplete scans and the project checks.

## Summary of Changes

Added five path-based views to lean and Mara's own rules. REQ-LEAN-CHANGE-IMPACT covers check selection and related implementations. REQ-LEAN-AFFECTED-RISKS reuses grounding. REQ-LEAN-VERIFICATION-GAPS follows validation and distinguishes incomplete scans. ADR-LEAN-CHECK-FILES records the output choice.

The affected-tests regression first failed with unknown-entry. All seven lean tests then passed through the shipped CLI. In a fresh project, three verification markers on two contracts yielded two rows for one file. Two one-row pages reproduced the full result.

`pnpm run checks` passed, including 43 release performance tests. Project and schema validation reported zero errors and warnings. The enforcement map had no missing or unavailable checks across both pages.

## Decisions made

- Select directly linked, non-retired contracts. Expand only risks through grounding. Exclude every input path from other implementation locations.
- Use one check row per contract and file. Path alone lost reasons, and marker locations repeated files. Use enforcement-links for individual declarations.
- Reuse the enforcement invariants for known gaps. Report unavailable when an incomplete scan could hide a needed check, including a structural check with only a test visible.
- Keep runtime results separate. The deferred design question is mara-d3xr0p.

## Workspace version

- [x] Set the workspace version to 0.4.1 for the lean views and verify Cargo.lock, CLI output and the three package names under ADR-DISPATCHED-RELEASE, REQ-CLI-MCP-PARITY and REQ-RUN-WITHOUT-TOOLCHAIN. Leave publication to the release workflow.

Locked Cargo metadata showed 0.4.1 for all six members. The CLI printed `mara 0.4.1` and the package helper returned the matching dispatcher and Linux tarball names. `pnpm run checks` passed on 0.4.1. No dependency versions changed.
