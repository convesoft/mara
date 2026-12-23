---
title: Publish a tags query for shell and load the bash grammar for it
status: done
type: feature
priority: critical
tags:
  - p0
  - shell
  - indexing
parent: mara-yp4pek
created_at: 2026-12-23T10:48:01Z
closed_at: 2026-12-23T10:50:54Z
---

tree-sitter-bash 0.25.1 ships no `queries/tags.scm`, and its module exports `tree_sitter_bash`, which a language named `shell` cannot load. The catalog entry of mara-1rp5fe needs a query at a merged commit of `main`.

- [x] Add `queries/shell/tags.scm` for both function syntaxes and the bash grammar release as a fixture.
- [x] Load the one grammar that a module exports when it does not have the language's own name.
- [x] Show marker owners, lookalikes in strings and here-documents, and the fallback through the CLI with the grammar in the cache.
- [x] Record why Mara has tags queries of its own.

Implements REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `queries/shell/tags.scm` finds functions of both syntaxes. The fixture is the release file of tree-sitter-bash 0.25.1.
- `grammar::module::language` picks the grammar that a module exports. A language named `shell` loads `tree_sitter_bash`.
- `crates/mara/tests/code/shell.rs` drives the CLI over `.sh`, `.bash` and one extensionless script. It covers a marker for the whole file, markers above and inside functions, `#` in strings, quoted and expanding here-documents, and the fallback without the grammar.
- Mara items: ADR-OWN-TAGS-QUERIES, REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Decisions made

- Mara keeps a tags query of its own where a grammar has none (ADR-OWN-TAGS-QUERIES). The published queries of Helix and Aider lack the captures that Mara reads.
- A module's only grammar is used when none has the language's name. The pin needs no new field, and the checksum still fixes the module.
- Only functions are declarations. A marker above an assignment belongs to the file or the function around it.
