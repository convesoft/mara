---
title: Discover Lean 4 tests and match LSpec results
status: done
type: feature
tags:
  - p2
  - lean
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-tbn7kd
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T19:19:54Z
---

Use [LSpec](https://github.com/argumentcomputer/LSpec) as the proposed runner. Identify named LSpec tests within groups. Exclude theorems, proof commands and ordinary definitions from test declarations.

- [x] Add the test query and check that a marker above a test belongs to that test. File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.
- [x] Capture an actual LSpec run with repeated names across groups. Establish which output identifies each case before choosing the reader. A build or proof alone supplies no passing case.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

- `queries/lean/tests.scm` finds LSpec 3 tests and their groups. In LSpec's own `LSpecTests/Main.lean` it finds all 74 tests and 12 groups. The name of a test or group whose title is computed or has an escape is its call, as `it title`, so that no plain title is taken for it. A test query can capture a name in several nodes for that. Theorems and `#eval` are no tests.
- `mara results read --reporter lspec --source <file>...` reads the console report of LSpec with `--color`. LSpec names no file, so `--source` gives every file that holds tests of the executable. A report without colors, without its last line, with other tests than that line counts, or with a line that LSpec does not write there is refused. So is one whose titles, messages or reasons hold terminal colors.
- A test query can leave out the quotes of a suite's name with `(#set! namespace.name.quoted)`. A test ends at its last text, not at the blank lines after it, so the scanner version is 11.
- Proof: `a_real_lspec_report_gives_each_contract_the_results_of_its_own_tests` reads a real report of LSpec at `b12338b` with 18 linked declarations, each with its expected state. In a fresh lean project with a live LSpec run, `tests-passed` passed for a passing linked test. It failed for a failing one and for a theorem, and without `--complete` it was unavailable.
- Proof: `an_lspec_case_gives_no_result_to_a_test_with_a_name_like_its_own` reads a real report with a failed resource, empty names, `::` in a group and line breaks in titles. `an_lspec_report_with_colors_in_its_text_is_refused` covers text that imitates the lines of other tests.
- mara-nz03e7 pins the query in the catalog after the merge.

Mara items: REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE, ADR-LSPEC-CONSOLE-REPORT.

## Decisions made

- ADR-LSPEC-CONSOLE-REPORT: read the colored console report and require its sources. LSpec writes no other report.
- Refuse a report whose titles, messages or reasons hold terminal colors. Reading on could give a test the result of another one.
- A case below a group whose name holds `::` or starts with a colon has no known place. Suites are joined with `::`, so `a::b` would equal `a` around `b`.
- A test with a computed or escaped title is `not_run`, as with Bats. LSpec reports only the result of the title.
