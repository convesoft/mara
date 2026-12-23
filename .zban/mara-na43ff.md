---
title: Index Go declarations and comment markers
status: in-progress
type: feature
priority: high
tags:
  - p1
  - go
  - indexing
parent: mara-yp4pek
created_at: 2026-12-22T19:20:44Z
---

Cover `.go` files including `_test.go`. Resolve types, functions and receiver methods in a project already configured for basic Go scans.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Distinguish identical method names on different receiver types. Check raw strings and package comments.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.
