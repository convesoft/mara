---
title: Read HTML comment markers and publish the HTML tags query
status: done
type: feature
tags:
  - p2
  - html
  - indexing
parent: mara-yp4pek
discovered_from: mara-sy1t27
created_at: 2026-12-23T10:46:27Z
closed_at: 2026-12-23T11:16:53Z
---

tree-sitter-html 0.23.2 ships no `queries/tags.scm`, so Mara needs its own. The catalog fetches queries by a commit of `main` (ADR-OWN-TEST-QUERIES in [test results](../docs/results.mara.md)), so the query must merge before mara-sy1t27 can pin it. A marker also cannot end in `-->` yet: `<!-- @mara implements REQ-X -->` is `invalid-marker`.

- [x] End a marker's text at `-->` when its comment starts with `<!--`, at both levels. Keep the bytes after the ID through `item rename`.
- [x] Add `queries/html/tags.scm` and the pinned fixture grammar. Show the owner of markers above repeated siblings, nested elements, void elements, scripts and styles through `get` and `relation list`.
- [x] Reject marker-like text in attribute values, scripts and styles. Check the fallback without the grammar.
- [x] Measure the scan of a large HTML file against its parse budget.

Implements REQ-CODE-MARKER-LINKS.

## Summary of Changes

- A comment that starts with `<!--` ends a marker at `-->`, at both levels. The basic scan goes on after it, so a line can hold several comments.
- `queries/html/tags.scm` makes each element a declaration with the name of its tag.
- Comments that tree-sitter-html finds inside a tag are no comments. It takes one from an attribute value that starts with `<!--`.
- A declaration ends at its last text. tree-sitter-html puts the blank space before the next tag inside an element without an end tag, so `get` returned the next line too.
- `crates/mara/tests/code/html.rs` covers owners, rename with LF and CRLF, and the fallback, through the CLI and the daemon.
- A debug build scans 1.2 MB with 40,000 sibling elements in 5.4 s, linear from 5,000 elements. Nesting 1,000 deep takes 1.4 s. At 2,000 the file falls back with `unavailable-grammar`.

## Decisions made

- ADR-NAME-ELEMENTS-BY-TAG: an element's name is its tag, not its `id` attribute. The query itself follows ADR-OWN-TAGS-QUERIES.
- An unclosed `<!--` at the start of an attribute value is a documented limitation of the grammar.
