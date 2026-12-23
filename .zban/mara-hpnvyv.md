---
title: Build the Lean 4 grammar module and publish its tags query
status: in-progress
type: feature
tags:
  - p2
  - lean
  - indexing
parent: mara-yp4pek
discovered_from: mara-tbn7kd
created_at: 2026-12-23T10:49:56Z
---

No Lean 4 grammar publishes a `.wasm` or a `tags.scm`. The catalog fetches both by URL (ADR-OWN-TEST-QUERIES in [test results](../docs/results.mara.md) pins Mara's own files by a commit of `main`), so Mara's build and query must merge before mara-tbn7kd can pin them.

- [ ] Choose a licensed grammar by how it parses real Lean 4 code. Build its module with a script that gives the same bytes again.
- [ ] Add `queries/lean/tags.scm` for namespaces, definitions, theorems and types. Show the owner of markers through `get` and `relation list` for documentation comments, attributes, nested comments, `… in` prefixes and equal names in two namespaces.
- [ ] End a declaration at its last text, although the grammar's node runs on over blank lines.
- [ ] Reject marker-like text in strings. Check the fallback without the grammar.

Implements REQ-CODE-MARKER-LINKS.
