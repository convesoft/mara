---
title: Match nextest results to the tests that verify a contract in lean
status: in-progress
type: feature
discovered_from: mara-d3xr0p
created_at: 2026-12-22T16:31:33Z
---

A lean project can see which nextest cases ran for each `@mara verifies` test and how each one ended. Mara finds the tests in source, reads the runner's JUnit report and joins both in Soufflé. A case that does not match exactly one test never counts as a pass. The contract is in docs/results.mara.md.

A gate over these results stays in mara-d3xr0p. Other runners are follow-up work.

- [ ] Specify REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT and REQ-LEAN-TEST-RESULTS with their decisions
- [ ] Supply `test_declaration` facts from a built-in Rust test query
- [ ] Add `mara results read` for nextest reports with declarative reporter profiles
- [ ] Ship the `test-results` view and `unmatched-cases` query in lean and in this repository
- [ ] Prove duplicate names, retries, skipped, missing, ambiguous and stale cases, then run it on Mara's own tests
