---
title: Add a TSX grammar and test query to the catalog
status: todo
type: feature
blocked_by:
  - mara-4pqr6m
  - mara-wf8ty3
  - mara-jkdzkt
discovered_from: mara-erbfdb
created_at: 2026-12-22T18:45:46Z
---

`mara code add typescript` declares `ts`, `mts` and `cts`. A `.tsx` file needs the grammar `tree-sitter-tsx.wasm` of the same release, so its tests and markers are read at the basic level only.

- [ ] Add `tsx` to `crates/mara/src/cli/code/catalog.toml` with the tags queries of TypeScript and JavaScript
- [ ] Add `queries/tsx/tests.scm` with the patterns of the TypeScript query, and pin it. Hold it equal to the JavaScript query with a row in `copies` of the test `copies_of_the_javascript_test_query_add_only_their_own_titles` in `crates/mara/src/cli/code/catalog.rs`
- [ ] Run the tests of `crates/mara/tests/code/declarations.rs` for a `.tsx` file with JSX
