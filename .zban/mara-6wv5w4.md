---
title: Index Soufflé Datalog declarations and comment markers
status: todo
type: feature
tags:
  - p2
  - souffle
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-pmjt08
created_at: 2026-12-22T19:20:44Z
---

Resolve mara-pmjt08 before indexing project rule programs. Honor its scope for `.dl` files and document how program identity, validation and code links interact.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Exercise relation declarations, multiple clauses for one relation and comments inside quoted facts. Verify the approved behavior when code and rule globs overlap.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-ADD-DOWNLOADS and REQ-CODE-MARKER-LINKS.
