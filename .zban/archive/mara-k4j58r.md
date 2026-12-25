---
title: Read every runner's report through shared stages and one runner table
status: done
type: task
tags:
  - test-results
  - audit
parent: mara-yp4pek
related:
  - mara-n62j92
created_at: 2026-12-24T08:29:57Z
closed_at: 2026-12-25T09:44:13Z
---

Goal: `mara results read` prints the same rows and takes the same options, with the same codes and, but for one refusal, the same messages. A new runner is one table entry with its decoder and its placing.

Context: found by the audit of mara-yp4pek at `6721d25`. Locations are as of that commit. Each of the eight readers was written whole by its own issue.
- `crates/mara/src/cli/results.rs` names a runner in a constant, in the help and the check of `--reporter`, in an option, in the table of options and runners (near 206), in an error code, in a `Source` variant and in two `match` arms (near 219 and 259). Each of the last five runners changed the file in 8 to 11 places.
- `Place`, `below`, `list` and `text` are in `results/crates.rs`, the module of Rust's crate roots, and `Outcome` is in `results/profile.rs`, the XML reader. `vitest.rs`, `go_test.rs` and `apex.rs` import from both.
- A repeated case becomes another attempt in three places: `pytest.rs` near 19, `lspec.rs` near 231, `go_test.rs` near 127.
- A file, package or script that failed outside its tests becomes one more `error` case in three: `vitest.rs` near 68, `go_test.rs` near 102, `pg_prove.rs` near 116.
- A case gets one place for each candidate file, or one without a path, in four: `crates.rs` near 82, `go_test.rs` near 54, `apex.rs` near 77, `lspec.rs` near 261.
- JSON is decoded with the same two messages in `vitest.rs` near 14, `apex.rs` near 28 and 86, `crates.rs` near 37 and `go_test.rs` near 24. A directory is walked in `pg_prove.rs` near 17 and `apex.rs` near 50.

Scope: a reader has three stages. It decodes the report, normalizes it into cases with attempts, and places each case with what the runner's option supplies.
- The decoders stay in Rust. No JSON profile reads a report (ADR-VITEST-JSON-REPORT), and no tree-sitter query does.
- The five options of runners, the three `invalid-…` codes of their files and the `runtests()` rule of `results.dl` stay as they are. Generalize that rule when a second runner has a case that any file can declare.

- [x] `Case`, `Place`, `Outcome`, the path below the project root and the JSON helpers are in a module that names no runner
- [x] One table lists each runner with its name, help, option, error code and whether it reads files or directories. The help and the check of `--reporter`, the refusal of another runner's option, and the dispatch read it
- [x] The refusal of an unknown `--reporter` names every runner. Today it names `bats`, `nextest` and `pytest`, the three with an XML profile, and nothing else that a test can run names the runners. This changes one message, and the maintainer approved it on 2026-12-24
- [x] The merge of attempts, the case for a failure outside tests, and the places of candidate files each exist once
- [x] `run`, `candidate`, `case`, `attempt` and `result` are written apart from the places, so that mara-n62j92 can reuse them for a result that is no test
- [x] ADR-REPORTER-PROFILES records the three stages, and rejects tree-sitter queries over reports: a capture is source text with its escapes and entities, the parser recovers from a report that was cut short, TAP and LSpec's console have no grammar, and `results read` would need pinned grammars. The maintainer agreed on 2026-12-24 to the stages and to decoders in Rust; show the new text of the decision in the pull request
- [x] The tests of `crates/mara/tests/results/`, `tests/template/results*` and `tests/performance/results*` pass unchanged but for a test of that refusal, and the rows of every fixture in `crates/mara/tests/fixtures/results/` are the same bytes before and after

Implements REQ-READ-TEST-REPORT. Keeps each runner's decision in `docs/results.mara.md`.

## Summary of Changes

- `results/cases.rs` holds the cases, places, outcomes, rows, path and JSON helpers of all readers and names no runner. `results/runners.rs` holds the one table. The usage, the help and check of `--reporter`, the refusals and the dispatch read it.
- `crates.rs` is now `nextest.rs`, so each runner has one file.
- The refusal of an unknown `--reporter` names all eight runners. `crates/mara/tests/support/reporters.rs` reads them from it, for mara-mf2rc4 and mara-vtprgq. `integration-scope.sh` selects the `results` suite for that helper; a suite that starts to use it must be added there.
- ADR-REPORTER-PROFILES records the three stages and rejects tree-sitter queries.

Proof: `pnpm run checks` exit 0 (789 functional and 51 optimized performance tests of `mara`). A script ran 389 calls of `mara` with the builds of `d37143bc` and of this change: the usage, every report fixture in both formats, and malformed reports, missing files and foreign options for each runner. `diff -r` of status, stdout and stderr shows one difference, the approved refusal of an unknown `--reporter`.

Ruled out:

- Table order as in the old help text. The usage and the refusal of a foreign option showed `go-list` before `base-path`, so the table keeps that order. The help of `--reporter`, which nothing prints because `results read` is no MCP tool, names the runners in the new order.
- An optional error code beside each option. Only a runner with a description file has one, so the kinds of placing are an enum.
- A generic decoder type for all formats. Case names depend on the placed path in Vitest, Bats and pgTAP, so each reader joins the shared stages itself.
