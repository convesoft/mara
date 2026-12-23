---
title: Discover Go tests and match results from go test
status: done
type: feature
priority: high
tags:
  - p1
  - go
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-na43ff
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T15:25:02Z
---

Use [go test](https://pkg.go.dev/cmd/test2json) as the proposed runner. Discover Go tests in `_test.go` files. Exercise `TestMain`, helpers, named `t.Run` subtests and table-driven cases.

- [x] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [x] Use `go test -json` across packages with identical function names. Account for parent and subtest events, skipped tests and a package failure outside a test.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

`queries/go/tests.scm` finds the tests, fuzz tests and examples that `go test` runs. `mara results read --reporter go-test --go-list <file>` reads the events of `go test -json` and places each case with the test files that `go list -json` gives. The guide is in [test results](../docs/results.mara.md). mara-svp98n pins the query in the catalog.

Verified with `pnpm run checks`, a committed report of a real Go 1.27.5 run, and the documented commands in a fresh project with `mara code add go --tests <commit>`: the gate passed for the passing test, failed for the failing one of the same name in another package, and passed nothing for stale or partial results. On 81 packages of Go's standard library, each of the 19,008 cases fitted one test, and each of the 3,197 test functions in the tested files had a case.

The template tests now give a debug build 60 s to load a grammar, as the code tests do. The Bats test there failed twice at the limit of 10 s on a busy machine.

Mara items: REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE, ADR-GO-TEST-JSON.

## Decisions made

- Read the events of `go test -json` and require `go list -json` beside them, without gotestsum (ADR-GO-TEST-JSON).
- Place a case in every test file of its package and require one declaration. A name that a package and its `_test` package both declare is `ambiguous`.
- Keep the files of both when the package list names a package twice, as for two builds or two modules with one path. Replacing the first ones let a pass count for a test that never ran.
- Give a subtest's result to its function. One skipped or failed subtest keeps the linked contract from passing.
- Show a test that never ended as `error`, and a package failure that no test explains as a case named after the package.
- Leave out benchmarks, because Go does not report the end of one that passed.
- Refuse a report with a line that is no JSON event.
