---
title: Read Blood test results in mara results read
status: in-progress
type: feature
priority: low
tags:
  - languages
  - blood
  - test-results
blocked_by:
  - mara-raza38
related:
  - mara-yp4pek
created_at: 2026-12-26T21:59:35Z
---

**Outcome.** `mara results read` turns the JSON report of `blood test --json` into test cases that match the Blood tests found in source. This pays off once a Blood project has accepted requirements with tests, so its priority is low.

**The report.** Observed with Blood 0.0.24 in a small package. The report is one JSON object. Its `choices` array has an entry for each selected test:

| Field | Holds |
| --- | --- |
| `name` | The namespace, a dot and the title, as `hello.greets`. A title can hold dots and spaces, as `app.deep.fails a.b` |
| `refusal` | Why a test did not compile, else an empty text. Such a test has no `observation` |
| `observation.stop` | `Complete` for a pass, `Failed` for a failed assertion |
| `observation.ran` | The number of cases that ran: 1 for a `test`, 100 for a `prop` |
| `observation.detail` | For a failed assertion, its message with file and line, as `(t_tests.blood:4)` |
| `cached` | Whether the pass is remembered from an earlier run |

- Blood's source at v0.0.24 (`TestStop`) also names `Skipped`, `Timeout`, `Crash`, `Gap` and `Drift`. No run has shown them yet.
- No field gives the file of a test that passed. The reader needs another way to [place its cases](../docs/results.mara.md#add-a-runner), such as `--source` for LSpec.
- Two tests with one name in one namespace stop the whole run. The report then has no choices, `"ok": false` and the reason in the top-level `refusals`. Such a report must not look like a complete run without tests.
- The top level counts the tests as `picked`, `executed`, `cached`, `passed`, `failed`, `skipped` and `refused`, which can show a report that Mara reads wrongly.
- `blood test --help` names no JUnit option.

**Question for the maintainer.** Blood skips a test that cannot have changed and reports its last pass with `"cached": true`. Does a cached pass count as evidence for the current candidate? The suggestion so far is to accept it locally and have CI set `BLOOD_NO_VERDICT_CACHE=1`. With that variable, the run above executed every test and marked none `cached`.

**Risk.** The JSON format may change between Blood releases. The report has a `compiler_hash`, but no format version was seen.

Follow [Add a runner](../docs/results.mara.md#add-a-runner).

- [x] Get the maintainer's answer about cached passes, and record it in the decision that says why Mara reads this report.
- [x] Capture real reports with a pass, a failed assertion, a test that does not compile, a skipped test and a cached pass. Give each `stop` value a result, and refuse an unknown one.
- [ ] Match each case to its test by namespace and title, also when the title holds dots. Tests of equal names in two packages prove neither.
- [ ] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, which cases cannot be placed, and the Blood release that the reader was tested with.

Implements REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

**Answer of the maintainer, 2026-12-26.** A cached pass counts as `pass`. The guide tells CI to set `BLOOD_NO_VERDICT_CACHE=1`, so that every test executes there. ADR-BLOOD-JSON-REPORT records it.

## The reader without the grammar

The reader is in `crates/mara/src/cli/results/blood.rs`, and ADR-BLOOD-JSON-REPORT is Draft. These need the grammar and `queries/blood/tests.scm` of mara-raza38:

- The row of `blood` in `REAL_REPORTS` in `crates/mara/tests/template/results.rs`, with its test of the lean views. `every_runner_has_a_test_of_its_real_report` fails until it exists. The sources in `crates/mara/tests/fixtures/results/blood/` have their markers.
- Links between the guide and the test declarations of Blood, then the acceptance of the decision.

Runs of Blood 0.0.24 on 2026-12-26 showed every `stop` value: `Timeout` with `@timeout`, `Crash` with endless recursion, `Gap` with the same test in `--engine vm`, and `Drift` with `--replay` after an edit of the test. A test with `@skip` is in `exclusions` and not in `choices`. A test without a verdict is also in the top-level `refusals`, so only a refusal that names no test refuses the report.

One file can have several `namespace` lines, and a test above the first has only its title as a name. The test query gives no suite, so tests of one title in one file are `ambiguous`, also below different namespaces.
