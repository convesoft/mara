---
title: Read Blood test results in mara results read
status: done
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
closed_at: 2026-12-26T23:45:56Z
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
- [x] Match each case to its test by namespace and title, also when the title holds dots. Tests of equal names in two packages prove neither.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, which cases cannot be placed, and the Blood release that the reader was tested with.

Implements REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

**Answer of the maintainer, 2026-12-26.** A cached pass counts as `pass`. The guide tells CI to set `BLOOD_NO_VERDICT_CACHE=1`, so that every test executes there. ADR-BLOOD-JSON-REPORT records it.

## State of 2026-12-26

The reader is in `crates/mara/src/cli/results/blood.rs`, and ADR-BLOOD-JSON-REPORT says why it works as it does. The lean views and the gate hold with real reports of Blood 0.0.24 and the fixture grammar of mara-raza38.

Runs showed every `stop` value: `Timeout` with `@timeout`, `Crash` with endless recursion, `Gap` with the same test in `--engine vm`, and `Drift` with `--replay` after an edit of the test. A test with `@skip` is in `exclusions` and not in `choices`. A test without a verdict is also in the top-level `refusals`, so only a refusal that names no test refuses the report.

Ruled out: placing a case by the namespaces of the files alone. Blood reports `"a\\n"` as source writes the title of the test `"a\n"`, so a pass counted for another test that failed.

## Findings of two reviews, fixed on 2026-12-26

Two packages with one namespace could give a pass of one to a failed test of the other, because the reader dropped or misread a test before it looked for names that occur twice. It now reads names as Blood's lexer does:

- A namespace goes on across lines and comments, and `r#test` in it is `test`.
- A comment can stand between `test` and its title.
- The title without its escapes finds the case, and the title as source writes it finds the test. An escaped title has its own result now. An escape that Blood does not know refuses the source.
- In `${…}` of a title, only braces and strings count. A byte order mark can start the file.
- The name of a test with a raw string as its title has no place, because Blood's grammar does not find that test. A block string as a title refuses the source.

The reader also refuses a pass that did not run all its cases, or did not use up its time under `--fuzz <n>s`, and a test without the field `observation`. It reads one source at a time.

**Proof.** The scanner and the grammar agree on the line and title of all 40,058 tests in the 6,236 `.blood` files of the tag v0.0.24 that the grammar parses. In the 12 others, the scanner finds the grammar's 321 tests and 5 more. For 34 files, `blood test --list` of 0.0.24 gives the names that the scanner gives, 1,298 tests with 75 escaped titles among them.

Ruled out: dropping titles with escapes, which hid a name that occurs twice, and a place for a test with a raw title, which left the other test of its name as the only one.

## Findings of the third review

- Blood gives a file of its standard library the namespace `std` when it names none. A pass of `std.t` there counted for a test `t` of another package's namespace `std`. A test above the first `namespace` line now has a place under both names.
- A bracket closed by another kind refuses the source, and a test that did not compile needs the field `observation` too.
- Not changed: a report that was edited to name another `engine` than its observation. Blood refuses such a test itself, so its reports have no such pass, and Mara cannot detect an edited report in general.
- Not changed, from the fourth review: `test "t"` and `test "std.t"` in one file without a namespace are `ambiguous` for the case `std.t`. Another case of the report could tell them apart, but no test gets a wrong result, and another title resolves it. The guide says so.

## Summary of Changes

- `mara results read --reporter blood --source <file>...` reads the report of `blood test --json` from Blood 0.0.24. It finds each case by the namespace and title of the tests in the sources.
- Names that occur twice are `ambiguous`, and a report that Blood refused, cut short or counts differently is refused.
- Proof: `pnpm run checks:fast`, and a live run in a fresh lean project with `mara code add blood` and Blood 0.0.24. `tests-passed` passed for a passing test and for a `prop` with an escaped title. It failed for a failing test and for another candidate. A cached pass passed.
- Limits: mara-sryn9a, a case with two places of which Mara indexes one. It is in the lean rules that all runners share.

Mara items: REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE, ADR-BLOOD-JSON-REPORT.
