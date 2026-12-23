---
title: Index Bash and POSIX sh declarations and comment markers
status: todo
type: feature
priority: critical
tags:
  - p0
  - shell
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-8dxxg2
created_at: 2026-12-22T19:20:44Z
---

Cover `.bash`, `.sh` and explicitly included extensionless scripts with both function syntaxes. Exercise an existing `[code.languages.shell]` configuration like Interbot’s.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check file-level smoke checks, comments above functions, quoted `#` and here-document bodies.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-ADD-DOWNLOADS and REQ-CODE-MARKER-LINKS.
