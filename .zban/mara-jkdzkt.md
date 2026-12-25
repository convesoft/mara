---
title: Hold the JavaScript and TypeScript test queries equal apart from TypeScript's expressions
status: in-progress
type: task
tags:
  - indexing
  - audit
parent: mara-yp4pek
related:
  - mara-jbpezf
created_at: 2026-12-24T08:30:30Z
---

Goal: a fix to the test query of JavaScript or TypeScript cannot leave the other one behind.

Context: found by the audit of mara-yp4pek at `6721d25`.
- `queries/typescript/tests.scm` is `queries/javascript/tests.scm` with `as_expression`, `non_null_expression`, `satisfies_expression` and `type_assertion` added to three patterns, and with another sentence in the comment at its head. The other 81 lines are equal.
- `code add` fetches each query as one file at a pinned commit and checks its checksum (ADR-OWN-TEST-QUERIES), so the queries cannot share a file.
- mara-jbpezf adds a third copy for TSX.

- [ ] A test fails when the two queries differ in anything but those four node types and that comment
- [ ] mara-jbpezf names this check for its TSX query

The test changes no query, so no pin changes. Relates to ADR-OWN-TEST-QUERIES.
