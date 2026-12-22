---
title: Run the npm install verification as Vitest tests
status: done
type: task
parent: mara-nz4zdy
blocked_by:
  - mara-wn2prp
  - mara-erbfdb
created_at: 2026-12-22T18:11:41Z
closed_at: 2026-12-22T19:16:46Z
---

`packages/mara-npm/scripts/verify-install.mjs` runs 17 `verifyCase` call sites through its own harness, so Mara has no result for its five `verifies` markers. ADR-SCRIPT-FREE-NPM-PACKAGES, REQ-RUN-WITHOUT-TOOLCHAIN and ADR-BUNDLED-DOCS have no other linked test, and REQ-CLI-MCP-PARITY has one marker here. `tests-passed` cannot pass for them.

- [x] Turn each case into a Vitest test in TypeScript, with the shared installation as setup. A failed setup must fail the run
- [x] Keep the cases in order, one at a time. The packages must run from their installed files in separate processes, never through Vite's module resolution
- [x] Keep the leftover check after each case: it ends only processes the verification started, by PID, and fails the case
- [x] Put each marker on the test that proves its contract, and update the paths in `.mara/config.toml` and AGENTS.md
- [x] Keep `mara-npm:verify-install` a separate uncached target, outside `mara-npm:test`, with both modes the release workflow uses: the packed tarballs and `--registry=<version>`
- [x] Write a Vitest JSON report (ADR-VITEST-JSON-REPORT rejects JUnit), and show that `tests-passed` judges the four contracts from it together with the other results of the same candidate

## Summary of Changes

- `packages/mara-npm/tests/install/verify-install.test.ts` holds the cases as Vitest tests. `scripts/verify-install.mjs` reads the two options, starts Vitest and keeps the files of a failed run.
- Each marker is on the test that proves its contract. `.mara/config.toml` reads `packages/mara-npm/tests/**/*.ts` and no JavaScript.
- `mara-npm:verify-install` writes `dist/verify-install.json`.

Checks: the full local checks pass. On this host the tarball mode gives the outcomes of the old script: 19 cases pass, and the three `GLIBC_` cases fail because the host's glibc is newer than the release runner's. `--registry` with the published 0.4.0 and 0.4.0-rc.2 also gives the old outcomes. A failed setup exits 1 with every case skipped. A leftover child and daemon were ended by PID and failed their case. `tests-passed` passes for the four contracts with the report, and fails without it.

## Decisions made

- ADR-VITEST-TYPESCRIPT: the installed-package tests run in `mara-npm:verify-install`, and a script starts Vitest for them, because Vitest's command line refuses `--registry`.
- The direct daemon case now also checks the daemon's process ID and executable, as the npx case did.
