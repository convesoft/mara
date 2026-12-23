---
title: Write Mara's declaration query for PostgreSQL
status: done
type: feature
priority: high
tags:
  - p1
  - sql
  - indexing
parent: mara-yp4pek
created_at: 2026-12-23T11:26:41Z
closed_at: 2026-12-23T11:29:56Z
---

The PostgreSQL grammar release ships no `tags.scm`, so `mara code add postgres` needs a query of Mara's own. A catalog entry names a commit of `main` (ADR-OWN-TAGS-QUERIES), so the query must be on `main` before mara-0ynmp5 can add the entry.

- [x] Choose the grammar and record the choice and the alternatives.
- [x] Add `queries/postgres/tags.scm`: named `CREATE` statements and `ALTER TABLE` are declarations.
- [x] Test it with the released grammar through `get` and `relation list`: schema-qualified names, overloads, dollar-quoted bodies, `--` inside values and the fallback without the grammar.

Implements REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `queries/postgres/tags.scm` finds the named `CREATE` statements and `ALTER TABLE`. tree-sitter-postgres 19.0.0 is a test fixture.
- `postgres::a_statement_owns_its_markers_and_quoted_text_holds_none` checks 49 owning statements, each also with comments before its name, 11 that leave the marker to the file, quoted text, function bodies, overloads and the fallback.
- On the 135 SQL files of pgTAP and supabase/auth, 706 of 760 added markers got their statement. 27 stood in quoted bodies and 27 above statements with a templated name.

Mara items: ADR-POSTGRES-GRAMMAR (new), REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-OWN-TAGS-QUERIES.

## Decisions made

- The grammar, the name `postgres` and the declarations: ADR-POSTGRES-GRAMMAR.
- The tests of `tests/code` allow a grammar 60 s to load. A debug build needs about 4.4 s for this one, too close to the limit of 10 s on a busy machine. A release build needs 0.35 s.
