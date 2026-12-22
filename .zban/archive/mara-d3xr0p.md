---
title: Gate lean contracts on the results of their linked tests
status: done
type: feature
discovered_from: mara-2nm3z4
created_at: 2026-12-22T15:13:56Z
closed_at: 2026-12-22T17:19:20Z
---

The maintainer asked for a gate in lean over supplied test results. You name contracts, and it passes only when every test linked with `verifies` passed for one candidate. Contract in docs/results.mara.md.

A read-only check once passed for a claim that also required safe deletion. The gate cannot see that, so its documentation must say that it judges results, not whether the tests cover the claim.

- [x] Specify the gate: which states fail it, which leave it unavailable, and what a pass does not say
- [x] Ship it in lean and in this repository
- [x] Prove flaky, skipped, ambiguous, stale, missing and incomplete results, a contract without a linked test, and a report from two builds
- [x] Run it on Mara's own tests

## Summary of Changes

- Lean and this repository register the gate `tests-passed` over `.mara/rules/results.dl`. The contract is REQ-LEAN-TEST-GATE in docs/results.mara.md.
- Tests cover each state, incomplete results, two candidates, unread code, a contract without a linked test, a retired one and a report from two builds.

On Mara's own tests, 70 of the 79 contracts with a `verifies` marker pass with the report of a debug run, and 73 with the report of the release performance run added. Of the other six, four have markers in `verify-install.mjs` (mara-erbfdb) and two need `reference_budgets`, which runs only by hand.

## Decisions made

- ADR-GATE-LINKED-TESTS: flaky, skipped and `not_a_test` fail the gate. It is unavailable unless the results are marked complete, also when every supplied result passed.
- The gate judges draft contracts too. It reports on tests, not on acceptance.
