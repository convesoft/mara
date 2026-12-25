---
title: Hold the JavaScript and TypeScript test queries equal apart from TypeScript's expressions
status: done
type: task
tags:
  - indexing
  - audit
parent: mara-yp4pek
related:
  - mara-jbpezf
created_at: 2026-12-24T08:30:30Z
closed_at: 2026-12-25T09:38:27Z
---

Goal: a fix to the test query of JavaScript or TypeScript cannot leave the other one behind.

Context: found by the audit of mara-yp4pek at `6721d25`.
- `queries/typescript/tests.scm` is `queries/javascript/tests.scm` with `as_expression`, `non_null_expression`, `satisfies_expression` and `type_assertion` added to three patterns, and with another sentence in the comment at its head. The other 81 lines are equal.
- `code add` fetches each query as one file at a pinned commit and checks its checksum (ADR-OWN-TEST-QUERIES), so the queries cannot share a file.
- mara-jbpezf adds a third copy for TSX.

- [x] A test fails when the two queries differ in anything but those four node types and that comment
- [x] mara-jbpezf names this check for its TSX query

The test changes no query, so no pin changes. Relates to ADR-OWN-TEST-QUERIES.

## Summary of Changes

The unit test `copies_of_the_javascript_test_query_add_only_their_own_titles` in `crates/mara/src/cli/code/catalog.rs` derives the TypeScript query from the JavaScript one and requires the file to equal it. It replaces the sentence about the other query and adds the four node types to each list of expressions. It also refuses those four in the JavaScript query. A further copy is one more row in its table `copies`, and mara-jbpezf names it for TSX. No query and no pin changed.

Proof:
- `pnpm run checks:fast`: exit 0, with the new test among those that passed.
- The built test ran against 391 scratch copies of `queries/`, each mounted over the real directory in a private namespace. It failed for all 388 that it must refuse: each line edited or removed in one query, a line appended to one, another node type in one list of one query, and each of the four node types in the JavaScript query, alone or in both. It passed for the unchanged files, the same edit in both, and a new shared node type in both.

Ruled out:
- Removing the four node types from the TypeScript query before comparing: it misses one that a pattern lacks.
- Skipping the whole head comment: a fix to its shared sentences could leave the other query behind.
- A test in `crates/mara/tests/code/`: mara-z412bw changes its helpers, and this test needs none.
- A `@mara verifies` marker: the test proves no claim of ADR-OWN-TEST-QUERIES or REQ-TEST-DECLARATIONS.
