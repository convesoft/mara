---
title: Include npm Vitest cases in Mara's test evidence
status: done
type: task
priority: high
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
closed_at: 2026-12-24T22:08:48Z
---

The normal mara-npm test run prints a summary. Repeating it with locations and Vitest JSON let Mara match 198 cases at 11746b8, including 27 linked cases for bundled docs and the Soufflé cache.

Mara items are REQ-READ-TEST-REPORT, REQ-LEAN-TEST-EXECUTION, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE. See packages/mara-npm/vitest.config.ts, AGENTS.md and docs/results.mara.md.

- [x] Save a fresh JSON report with test locations during the normal npm suite. Preserve readable output and runner failure status. Keep the separate install report intact.
- [x] Automate combining the Vitest and per-crate nextest reports for the same checkout and candidate with mara results read. Show linked cases in test-results and inspect test-execution and unmatched-cases.
- [x] Prove that a stale or missing report cannot stand for a successful run. Keep partial evidence explicit when other suites did not run. Account for the custom diagnostic_memory check without dropping unmatched results.

## Summary of Changes

`pnpm run test` now also leaves `target/vitest/mara-npm.json`, with the location of each test. The new `pnpm run test:evidence` removes earlier reports, runs the suites and gives their fresh reports to Mara for one candidate. It writes the rows of test-results, test-execution and unmatched-cases to `target/evidence/`. The decision is ADR-TEST-EVIDENCE. The install report stays separate.

Proof with the real suites and the Mara of this worktree:

- **Full run.** 1,267 cases from 7 reports: 1,062 nextest and 205 Vitest. Linked tests: 555 pass and 31 not_run. All tests: 1,266 pass and 46 not_run. The tests not run are the packed installs and the ignored or release performance tests. The only unmatched case is `mara-engine::diagnostic_memory`, which stays in the output and must be reported.
- **Partial run.** `test:evidence mara-npm` passes, says PARTIAL and leaves 552 linked tests of other suites unavailable.
- **Failed run.** A temporary failing linked test in a disposable clone gave exit 1 and the state fail.
- **Missing report.** A broken Vitest configuration after an earlier report gave exit 1, "no evidence", and no evidence directory.
- **Stale rows.** The linked tests of `souffle-cache.test.ts` became stale for another candidate name and unavailable after a line was added to the file. None stayed pass.
- **Regression tests.** Seven cases in `packages/mara-npm/tests/test-evidence.test.ts` cover these paths with stand-ins for pnpm and cargo.
- `pnpm run checks:fast` passes. The comparison with 339b587 is complete and shows no lost test or link.

The first review found that a focused test run in the same checkout could replace a report before Mara read it. Vitest now writes to a file of the evidence run. The output of the run must name the run ID in each crate report. With 25 focused npm runs during the evidence run, all 205 cases remained. A replaced `mara-engine` report gave exit 1 and no evidence.

Ruled out: accepting suites from the Nx cache. After two runs of the same inputs, Nx restored the report of the first with the output of the second. The run IDs differed, and the evidence command refused a valid run until the source changed. It now passes `--skip-nx-cache`.

Ruled out: reading each page with `--no-daemon`. Every page evaluated the rules again, which took 107 s for 21 pages. The daemon of the same build returned identical rows in 17 s.

Mara items: ADR-TEST-EVIDENCE, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-EXECUTION, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE.
