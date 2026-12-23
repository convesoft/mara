---
title: Discover Bats tests and match their results to shell checks
status: done
type: feature
priority: critical
tags:
  - p0
  - shell
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-1rp5fe
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T11:47:38Z
---

Use [Bats](https://bats-core.readthedocs.io/en/stable/writing-tests.html) for Bash and POSIX sh projects. Bats runs the suite in Bash. The tests invoke scripts with the appropriate interpreter.

- [x] Include `.bats` files in discovery. Attach a preceding `@mara verifies` marker to the named `@test` block. Exclude setup, teardown, helpers and test-like text inside strings.
- [x] Run a Bats suite that exercises both a Bash script and a POSIX sh script. Import its [JUnit report](https://bats-core.readthedocs.io/en/stable/usage.html). Exercise identical titles in different files and a skipped test.
- [x] Run `results read`, `test-results` and `tests-passed` on a disposable project with a linked passing test and a failing one. Keep missing, skipped, ambiguous and stale evidence from passing.
- [x] Document how to produce and import the report, what identifies a case, and which cases cannot be placed reliably.
- [x] File the [catalog pin](../docs/results.mara.md#test-declarations) follow-up under mara-yp4pek, blocked by this issue, so it can name the merged query commit.

Implements REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

## Summary of Changes

`queries/shell/tests.scm` finds `@test` blocks and `# @test` functions. `mara results read --reporter bats --base-path <path>` reads Bats's JUnit report. `mara code add shell` also includes `**/*.bats`. The guide is in [test results](../docs/results.mara.md). mara-e3rv6n pins the query in the catalog.

- The bash grammar has no node for an `@test` block. `crates/mara/src/grammar.rs` extends a test from `@test.open` over its indented body to `@test.close`.
- On 2,908 `@test` lines of public suites (bats-core, asdf, rbenv, dokku and others), the query missed 7: six odd titles in bats-core's own fixtures and one test that the grammar cannot parse. It gave no false test.
- The committed report is from a real Bats 1.13.0 run over a Bash script and a POSIX sh script. The template test links passing, failing, skipped and unplaceable tests to contracts and covers stale, partial and ambiguous results.
- The commands of the guide ran in a fresh project with `mara code add shell --tests <commit>`.

Mara items: REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE, ADR-BATS-JUNIT-REPORT.

## Decisions made

- `results read` requires `--base-path` for Bats, because the report never names the directory that its files are relative to (ADR-BATS-JUNIT-REPORT).
- `--cargo-metadata` and `--base-path` are rejected for every runner but their own.
- A title that Bash expands is a derived test, and its case counts for no test.
- Test queries can use `@test.open`, `@test.close`, `(#set! test.name.quoted)` and `(#set! line.start)`. The first review found that `echo @test "x" {` in a test gave a test of its own, which could take a marker and pass for the failing test around it. Bats reads lines, so the query now does too. The second review found that a test whose end the grammar hides could reach over a test that Mara does not recognize. The third found the same with a `# @test` block without `()`. The common cause was to take the first `}` for the end of the test. A test now has only the lines that are indented deeper than it, up to a `}` at its own indentation, and no line that holds `@test`. A general `#offset!` evaluator was written and dropped as more than this language needs.
