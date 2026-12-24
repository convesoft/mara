---
title: Index Lua declarations and comment markers
status: draft
type: feature
priority: low
tags:
  - p3
  - lua
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-4pqr6m
  - mara-wf8ty3
created_at: 2026-12-22T19:20:44Z
---

Cover `.lua` local functions, module functions and colon methods.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check long comments, long strings and a local function shadowing a module function.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-ADD-DOWNLOADS and REQ-CODE-MARKER-LINKS.
