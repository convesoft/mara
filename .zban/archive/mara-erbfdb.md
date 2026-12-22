---
title: Match Vitest results to the tests that verify a contract
status: done
type: feature
parent: mara-nz4zdy
blocked_by:
  - mara-wn2prp
discovered_from: mara-m07j1y
created_at: 2026-12-22T16:37:01Z
closed_at: 2026-12-22T18:56:57Z
---

Extend docs/results.mara.md to Vitest, the next runner the maintainer uses. Its JUnit report can name the file (`addFileAttribute`) but gives no line.

- [x] Add JavaScript and TypeScript grammars to the catalog and a test query for `describe`, `test`, `it`, their modifiers and `.each`
- [x] Give a marked test call an owning declaration, because the upstream `tags.scm` has none for it
- [x] Add a Vitest reporter profile and match parameterized titles without guessing
- [x] Match parameterized Rust tests such as `#[rstest]` the same way. nextest reports one case for each set of values
- [x] Run it end to end on the Vitest tests of `packages/mara-npm`
- [x] Use the queries of Neotest and Zed as references. The Jest query of Neotest missed `test.skip`, and the one of Zed missed a title in backticks

## Decisions made

- Read Vitest's JSON report, not its JUnit report, and match a case by the line of its test call ([ADR-VITEST-JSON-REPORT](../docs/results.mara.md#01MAFH525G4P32NC704763CMC6), [ADR-FIT-BY-LINE-OR-NAME](../docs/results.mara.md#01MAFH527C2BWJ88XK696QHSZR)). This changes two accepted items. ADR-REPORTER-PROFILES said that every report goes through one XML reader, and REQ-LEAN-TEST-RESULTS said that a case is matched by path, modules and name.
- `test_case` rows get a `line`, and `test_declaration` rows get `case_names`. The state `unknown_crate` becomes `unknown_file`. None of these is in a release yet, so no version changes.
- Neotest's Jest query and Zed's query were references only. The tests cover `test.skip` and titles in backticks, which those two missed.
- `test.extend` functions are `not_a_test`. TSX is left to a follow-up issue.

- This repository indexes `packages/mara-npm/tests/*.ts` at the grammar level. The tests of the Soufflé cache and of the bundled docs name the decisions that they verify.

## Summary of Changes

- #192 added the grammars, the test queries, the Vitest reader and the matching by line. The second pull request pins the queries of commit `3238eb1` in the catalog and in this repository's configuration.
- Checks: `pnpm run checks`, and `results read` with `tests-passed` on a real run of `packages/mara-npm`. All 143 cases fit a test, and the gate passes for ADR-SOUFFLE-USER-CACHE.
- ADR-BUNDLED-DOCS still fails the gate, because `verify-install.mjs` is no test. mara-k37zp5 changes that.
