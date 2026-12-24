---
title: Include npm Vitest cases in Mara's test evidence
status: todo
type: task
priority: high
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
---

The normal mara-npm test run prints a summary. Repeating it with locations and Vitest JSON let Mara match 198 cases at 11746b8, including 27 linked cases for bundled docs and the Soufflé cache.

Mara items are REQ-READ-TEST-REPORT, REQ-LEAN-TEST-EXECUTION, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE. See packages/mara-npm/vitest.config.ts, AGENTS.md and docs/results.mara.md.

- [ ] Save a fresh JSON report with test locations during the normal npm suite. Preserve readable output and runner failure status. Keep the separate install report intact.
- [ ] Automate combining the Vitest and per-crate nextest reports for the same checkout and candidate with mara results read. Show linked cases in test-results and inspect test-execution and unmatched-cases.
- [ ] Prove that a stale or missing report cannot stand for a successful run. Keep partial evidence explicit when other suites did not run. Account for the custom diagnostic_memory check without dropping unmatched results.
