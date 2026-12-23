---
title: Write the tags query of the CSS grammar
status: done
type: task
tags:
  - p2
  - css
  - indexing
parent: mara-yp4pek
discovered_from: mara-qaytfg
created_at: 2026-12-23T10:46:53Z
closed_at: 2026-12-23T10:55:35Z
---

Goal: `mara code add css` can pin a tags query for the CSS grammar, which mara-qaytfg adds to the catalog.

Context: tree-sitter-css 0.25.0 ships no `queries/tags.scm`. A catalog entry needs the URL of one, and the catalog names only commits of the main branch, so the query has to be merged before mara-qaytfg can pin it. ADR-OWN-TEST-QUERIES keeps the queries that Mara writes in `queries/` and fetches them by commit.

- [x] `queries/css/tags.scm` captures every rule by its selector list and every at-rule by its keyword
- [x] A test runs it with the official 0.25.0 release grammar through `relation list` and `get` on nested rules, at-rules without a block and a file that the grammar parses only in part

Prepares REQ-CODE-MARKER-LINKS for CSS.

## Summary of Changes

- `queries/css/tags.scm` captures rules and at-rules. The release module of tree-sitter-css 0.25.0 is a test fixture.
- Checked with `cargo nextest run -p mara --test code -E "test(css::)"` and `pnpm run checks`.

## Decisions made

- An at-rule is named by its keyword, as `@media`. A capture is one node, and no node of the grammar spans the keyword and its condition. The condition also holds error nodes where the grammar is older than the syntax, as in `@page :first`.
- The selectors of keyframes, as `50%`, are no declarations. Their `@keyframes` owns the markers inside it.
- The grammar loses an at-rule whose range has two comparisons, as `@media (20em <= width <= 40em)`. The rules inside it stay.
