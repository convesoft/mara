---
title: Write Mara's declaration query for YAML
status: done
type: feature
priority: critical
tags:
  - p0
  - yaml
  - indexing
parent: mara-yp4pek
created_at: 2026-12-23T10:47:25Z
closed_at: 2026-12-23T10:51:59Z
---

The YAML grammar release ships no `tags.scm`, so `mara code add yaml` needs a query of Mara's own. A catalog entry names a commit of `main` ([test declarations](../docs/results.mara.md#test-declarations)), so the query must be on `main` before mara-eanggz can add the entry.

- [x] Add `queries/yaml/tags.scm`: each key of a block mapping, and each sequence item with a `name`, is a declaration.
- [x] Test it with the released grammar through `get` and `relation list`: job keys, named steps with a multiline `run`, quoted scalars, block scalars, repeated keys in separate documents and the fallback without the grammar.
- [x] End a declaration before the comment that belongs to the next key. The grammar puts that comment inside the node of the key before it.

Implements REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `queries/yaml/tags.scm` finds each key of a block mapping and each sequence item with a `name`. tree-sitter-yaml 0.7.2 is a test fixture.
- `Outline::new` ends a declaration before the comments at its end that are indented no deeper than it. `get` of a job no longer returns the marker above the next job, and a comment at the end of the file belongs to the file.
- Each comment's surrounding blank space is read once, so nested declarations cost linear work. The first review found the quadratic case, which `ends_nested_declarations_in_time_proportional_to_the_file` now covers.
- Proof: `cargo nextest run --package mara -E 'binary(code) and test(yaml::)'`, the engine test `a_declaration_ends_before_the_comments_that_are_not_indented_below_it`, and `pnpm run checks`. In a disposable project, 58 markers placed above the jobs and named steps of this repository's workflows each had the right owner.

Mara items: REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-OWN-TAGS-QUERIES.

## Decisions made

- Mara's own tags query is published by commit, as its test queries are (ADR-OWN-TAGS-QUERIES).
- An unnamed step has no declaration of its own. A marker above it belongs to `steps`.
- A quoted key or name keeps its quotes, because a declaration's name is the text of its `@name` capture.

## Found and left alone

- The grammar counts rows in 16 bits, so it finds nothing after line 32,767 of a file. A template expression at the start of a Helm template can hide its comments. mara-eanggz documents both.
