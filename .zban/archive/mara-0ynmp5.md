---
title: Index SQL and PostgreSQL declarations and comment markers
status: done
type: feature
priority: high
tags:
  - p1
  - sql
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-fz321j
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T12:57:18Z
---

Cover `.sql` migrations, schema-qualified tables, views and functions in PostgreSQL. Document which statements own markers and which remain at file level.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Check dollar-quoted function bodies, `--` inside values and overloaded functions.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `mara code add postgres` pins tree-sitter-postgres 19.0.0 with the query of mara-fz321j at commit 33ce828 and reads `**/*.sql`.
- [SQL and PostgreSQL](../../docs/code.mara.md#sql-and-postgresql) lists which statements own markers, which leave them to the file, and which text hides them.
- `postgres::a_statement_owns_its_markers_and_quoted_text_holds_none` now pins the grammar through `code add`.
- In a fresh project with the released files, `code add`, `get`, `relation list` and `project validate` gave the documented results. Without the cached grammar, `relation list` fell back to lines with a diagnostic and `item rename` refused. After `code add` restored the cache, `item rename` rewrote the markers and left quoted text alone.

Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, ADR-POSTGRES-GRAMMAR, ADR-OWN-TAGS-QUERIES.

## Decisions made

- `code add` includes `.sql` only. A project with other extensions adds a pattern.
