---
title: Index SQL and PostgreSQL declarations and comment markers
status: todo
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
---

Cover `.sql` migrations, schema-qualified tables, views and functions in PostgreSQL. Document which statements own markers and which remain at file level.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check dollar-quoted function bodies, `--` inside values and overloaded functions.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.
