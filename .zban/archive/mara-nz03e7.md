---
title: Pin the Lean 4 test query in the catalog
status: done
type: task
tags:
  - p2
  - lean
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-yk539z
created_at: 2026-12-23T18:15:12Z
closed_at: 2026-12-23T20:17:13Z
---

Pin the Lean 4 test query in the catalog, so that `mara code add lean` gives LSpec discovery without `--tests`. A query can be pinned only at a commit of `main`, so this waits for the merge of mara-yk539z.

- [x] Add `tests` with that commit and the checksum of `queries/lean/tests.scm` to `[languages.lean]` in `crates/mara/src/cli/code/catalog.toml`.
- [x] Drop `--tests` from the [LSpec guide](../docs/results.mara.md#match-lspec-cases-to-linked-tests).
- [x] In a fresh lean project without overrides, run `code add lean`, LSpec, `results read` and `test-results`. Check that a passing linked test is `pass` and a failing one `fail`.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Summary of Changes

- The catalog pins `queries/lean/tests.scm` at `94f76d0`, the merge of #244, so `mara code add lean` pins the test query without `--tests`. The LSpec guide drops that option.
- Proof: in a fresh lean project without overrides, `mara code add lean` fetched the grammar and the query from GitHub. With a live LSpec run, `test-results` gave `pass` for the passing linked test, `fail` for the failing one and `not_a_test` for a theorem. `tests-passed` passed only for the first, and not without `--complete`.
- The ignored test that adds every catalog language from its real repository passes.

Mara items: REQ-TEST-DECLARATIONS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Decisions made

None.
