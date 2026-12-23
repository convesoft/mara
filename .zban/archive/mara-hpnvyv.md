---
title: Build the Lean 4 grammar module and publish its tags query
status: done
type: feature
tags:
  - p2
  - lean
  - indexing
parent: mara-yp4pek
discovered_from: mara-tbn7kd
created_at: 2026-12-23T10:49:56Z
closed_at: 2026-12-23T12:15:58Z
---

No Lean 4 grammar publishes a `.wasm` or a `tags.scm`. The catalog fetches both by URL (ADR-OWN-TEST-QUERIES in [test results](../docs/results.mara.md) pins Mara's own files by a commit of `main`), so Mara's build and query must merge before mara-tbn7kd can pin them.

- [x] Choose a licensed grammar by how it parses real Lean 4 code. Build its module with a script that gives the same bytes again.
- [x] Add `queries/lean/tags.scm` for namespaces, definitions, theorems and types. Show the owner of markers through `get` and `relation list` for documentation comments, attributes, nested comments, `… in` prefixes and equal names in two namespaces.
- [x] End a declaration at its last text, although the grammar's node runs on over blank lines.
- [x] Reject marker-like text in strings. Check the fallback without the grammar.

Implements REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `scripts/build-lean-grammar.sh` builds the unmodified source of tree-sitter-lean-lazy at `f5ff94e` with tree-sitter 0.26.9. Three builds in different directories gave the same bytes. The module and its MIT licence are test fixtures, so a catalog entry can name them at a commit of `main`.
- `queries/lean/tags.scm` finds namespaces, definitions, theorems, structures, classes, inductive types, instances and examples. One or two `… in` commands before a declaration belong to it.
- `Outline::new` ends a declaration at its last text. The Lean grammar's nodes run on over blank lines to the next token. The scanner version is now 7.
- Proof: `cargo nextest run -p mara --test code -E 'test(lean)'`, the engine test `a_declaration_ends_with_its_last_text`, and `pnpm run checks`. In a disposable project, `mara code add lean --repository` pinned the module from a loopback server. Of 1,117 markers placed above declarations in 120 mathlib files, 1,116 had the right owner. The other one stood in a documentation comment, where it is no marker.

Mara items: REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-LEAN-LAZY-GRAMMAR, ADR-OWN-TAGS-QUERIES.

## Decisions made

- ADR-LEAN-LAZY-GRAMMAR records the grammar, how Mara builds it and the rejected grammars.
- A `namespace` owns only its own line. The grammar has no node for its extent.
- An instance without a name and an `example` go by their keyword.
- Sections, `mutual` blocks, fields, constructors and `where` helpers have no declaration of their own.

## Found and left alone

- After three or more `… in` commands, a marker above them belongs to the file. mara-tbn7kd documents the supported forms.
