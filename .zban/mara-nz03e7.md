---
title: Pin the Lean 4 test query in the catalog
status: todo
type: task
tags:
  - p2
  - lean
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-yk539z
created_at: 2026-12-23T18:15:12Z
---

Pin the Lean 4 test query in the catalog, so that `mara code add lean` gives LSpec discovery without `--tests`. A query can be pinned only at a commit of `main`, so this waits for the merge of mara-yk539z.

- [ ] Add `tests` with that commit and the checksum of `queries/lean/tests.scm` to `[languages.lean]` in `crates/mara/src/cli/code/catalog.toml`.
- [ ] Drop `--tests` from the [LSpec guide](../docs/results.mara.md#match-lspec-cases-to-linked-tests).
- [ ] In a fresh lean project without overrides, run `code add lean`, LSpec, `results read` and `test-results`. Check that a passing linked test is `pass` and a failing one `fail`.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.
