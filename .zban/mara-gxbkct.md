---
title: Give invariants only documents as unread documents
status: todo
type: bug
priority: low
discovered_from: mara-sbf41e
created_at: 2026-12-23T07:12:10Z
---

In `project validate`, the diagnostics of the generation also hold those of the code scan (`Inputs::generation` with `CodeReads::Scan` in `crates/mara/src/inputs.rs`). `Generation::unread_documents` therefore gives an invariant that reads `unread_document` a row for each code file that could not be read. The [fact bridge](../docs/rules/index.mara.md) says that the relation names only places that leave out or could hide a document. Queries, views and gates are correct. No shipped invariant reads the relation.

Found by reading the code, not reproduced.

- [ ] An invariant that reads `unread_document` gets no row for an unreadable code file.
