---
title: Match nextest results to the tests that verify a contract in lean
status: done
type: feature
discovered_from: mara-d3xr0p
created_at: 2026-12-22T16:31:33Z
closed_at: 2026-12-22T16:51:47Z
---

A lean project can see which nextest cases ran for each `@mara verifies` test and how each one ended. Mara finds the tests in source, reads the runner's JUnit report and joins both in Soufflé. A case that does not match exactly one test never counts as a pass. The contract is in docs/results.mara.md.

A gate over these results stays in mara-d3xr0p. Other runners are follow-up work.

- [x] Specify REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT and REQ-LEAN-TEST-RESULTS with their decisions
- [x] Supply `test_declaration` facts from a built-in Rust test query
- [x] Add `mara results read` for nextest reports with declarative reporter profiles
- [x] Ship the `test-results` view and `unmatched-cases` query in lean and in this repository
- [x] Prove duplicate names, retries, skipped, missing, ambiguous and stale cases, then run it on Mara's own tests

## Summary of Changes

- Mara's own Rust test query supplies `test_declaration` facts to `mara.dl`, now at format version 2.
- `mara results read` turns nextest JUnit reports into `test_case` rows through declarative reporter profiles.
- Lean ships the `test-results` view and the `unmatched-cases` query. This repository uses both, and its nextest runs write `target/nextest/default/junit.xml`.
- REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT and REQ-LEAN-TEST-RESULTS are Accepted and have verifying tests.

Checks: the full `pnpm run checks` passed. Breaking the ambiguity rule, the retry rule or the test query each failed a test. With the query a cold scan of this repository took 0.549 s, without it 0.548 s (medians of 11 release runs).

On Mara's own suite every linked Rust test got a state. `mara-engine::diagnostic_memory` has no declaration, because it runs without the test harness. Six markers are `not_a_test`: five in `verify-install.mjs`, which has no test query, and one on the helper `compare` in `crates/mara/tests/code/main.rs`.

## Decisions made

- ADR-OWN-TEST-QUERIES: Mara ships its own test query with Neotest's capture names. It rejects a predicate it cannot evaluate.
- ADR-CASE-BY-CRATE-ROOT: a nextest case is placed by the crate root from `cargo metadata` and Rust's module file rules, because the report has no file or line.
- ADR-REPORTER-PROFILES: reporter profiles are declarative, with a subset of XPath 1.0.
- `mara results read` is a CLI operation only, not an MCP tool.
- A report or crate description over 64 MiB, or a report with a DTD, is refused.
