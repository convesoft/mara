---
title: Run the npm install verification as Vitest tests
status: in-progress
type: task
parent: mara-nz4zdy
blocked_by:
  - mara-wn2prp
  - mara-erbfdb
created_at: 2026-12-22T18:11:41Z
---

`packages/mara-npm/scripts/verify-install.mjs` runs 17 `verifyCase` call sites through its own harness, so Mara has no result for its five `verifies` markers. ADR-SCRIPT-FREE-NPM-PACKAGES, REQ-RUN-WITHOUT-TOOLCHAIN and ADR-BUNDLED-DOCS have no other linked test, and REQ-CLI-MCP-PARITY has one marker here. `tests-passed` cannot pass for them.

- [ ] Turn each case into a Vitest test in TypeScript, with the shared installation as setup. A failed setup must fail the run
- [ ] Keep the cases in order, one at a time. The packages must run from their installed files in separate processes, never through Vite's module resolution
- [ ] Keep the leftover check after each case: it ends only processes the verification started, by PID, and fails the case
- [ ] Put each marker on the test that proves its contract, and update the paths in `.mara/config.toml` and AGENTS.md
- [ ] Keep `mara-npm:verify-install` a separate uncached target, outside `mara-npm:test`, with both modes the release workflow uses: the packed tarballs and `--registry=<version>`
- [ ] Write a JUnit report, and show that `tests-passed` judges the four contracts from it together with the other results of the same candidate
