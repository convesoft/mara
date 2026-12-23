---
title: Discover SQL and PostgreSQL tests and match pgTAP results
status: done
type: feature
priority: high
tags:
  - p1
  - sql
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-0ynmp5
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T15:38:52Z
---

Use [pgTAP](https://pgtap.org/pg_prove.html) as the proposed runner. Find pgTAP tests in SQL scripts and PostgreSQL test functions. Distinguish test statements from setup, planning and cleanup.

- [x] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [x] Run `pg_prove` against a disposable PostgreSQL database. Preserve TAP case identity for repeated descriptions, failed assertions, skips and an aborted plan.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

`queries/postgres/tests.scm` finds pgTAP assertions and the functions that `runtests()` runs. `mara results read <directory> --reporter pg_prove` reads the TAP that `pg_prove` keeps for each script. One rule in `results.dl` places a function that `runtests()` ran by its name.

The fixtures hold real TAP of pg_prove 3.37, pgTAP 1.3 and PostgreSQL 17.12, with a failed assertion, a repeated description, `todo()` and `skip()` in a script and in a function, a computed description, a message of five bytes for `throws_ok`, descriptions with `# TODO` in them, a script that stops and one without a plan. In a fresh project with a live database, the guide's `pg_prove` and `results read` commands gave the linked passing assertion and the linked failing function their cases, and `tests-passed` passed the first and failed the second. That project had the test query in its cache, because `--tests` needs a published commit.

- `mara-48ckay`: `query report` gives no proof for a `not_run` row in any language, because Soufflé crashes. The gate outcomes are right.
- `mara-y9yfh8`: pin the query in the catalog.

Mara items: REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE, ADR-PGTAP-RAW-TAP.

PostgreSQL 17 with pgTAP 1.3 accepted 69,691 generated calls of all 205 assertions with strings, arrays, casts and numbers as arguments, and last strings that also read as an array, a number or a boolean. Their output shows which take the last string for the description. For 3,417 that failed, as they need valid SQL, the overload that PostgreSQL chose shows it. The query gives each call exactly one name and never takes a value for a description. The number of arguments alone, tried first, named 872 of an earlier 20,187 calls wrongly.

## Decisions made

- pgTAP is the framework and `pg_prove` the runner, and Mara reads the raw TAP of `PERL_TEST_HARNESS_DUMP_TAP`, not a JUnit report (ADR-PGTAP-RAW-TAP).
- An assertion is identified by its script and plain description, and a test function by its name with the schema, in any file.
- A function that `runtests()` ran is `skipped` or `fail` when one of its assertions was skipped or failed after `todo()`, although pgTAP passes it.
- An assertion is a test only as a statement of its own. Without a description, or with a computed one, its name is the whole call. So is that of a call whose last string pgTAP could take for a value. That includes a string that PostgreSQL reads as an array, `'{…}'`.
- pgTAP writes the same line for `checks # TODO items` and for `checks` under `todo('items')`. Such a case fits both, so it is `ambiguous` when a script has both.
- A script that stopped gives one more case with the result `error`. The assertions that it did not reach are `not_run`.
