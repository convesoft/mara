---
title: Read every runner's report through shared stages and one runner table
status: todo
type: task
tags:
  - test-results
  - audit
parent: mara-yp4pek
related:
  - mara-n62j92
created_at: 2026-12-24T08:29:57Z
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

- [ ] `Case`, `Place`, `Outcome`, the path below the project root and the JSON helpers are in a module that names no runner
- [ ] One table lists each runner with its name, help, option, error code and whether it reads files or directories. The help and the check of `--reporter`, the refusal of another runner's option, and the dispatch read it
- [ ] The refusal of an unknown `--reporter` names every runner. Today it names `bats`, `nextest` and `pytest`, the three with an XML profile, and nothing else that a test can run names the runners. This changes one message, so get the maintainer's approval first (AGENTS.md, Owning an issue)
- [ ] The merge of attempts, the case for a failure outside tests, and the places of candidate files each exist once
- [ ] `run`, `candidate`, `case`, `attempt` and `result` are written apart from the places, so that mara-n62j92 can reuse them for a result that is no test
- [ ] ADR-REPORTER-PROFILES records the three stages, and rejects tree-sitter queries over reports: a capture is source text with its escapes and entities, the parser recovers from a report that was cut short, TAP and LSpec's console have no grammar, and `results read` would need pinned grammars. The maintainer agreed on 2026-12-24 to the stages and to decoders in Rust; show the new text of the decision in the pull request
- [ ] The tests of `crates/mara/tests/results/`, `tests/template/results*` and `tests/performance/results*` pass unchanged but for a test of that refusal, and the rows of every fixture in `crates/mara/tests/fixtures/results/` are the same bytes before and after

Implements REQ-READ-TEST-REPORT. Keeps each runner's decision in `docs/results.mara.md`.
