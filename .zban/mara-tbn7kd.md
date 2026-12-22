---
title: Index Lean 4 declarations and comment markers
status: todo
type: feature
tags:
  - p2
  - lean
  - indexing
parent: mara-yp4pek
created_at: 2026-12-22T19:20:44Z
---

Cover `.lean` namespaces, definitions and theorems like those in Increment’s statechart tooling.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check nested comments, documentation comments and identical local names in different namespaces.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-ADD-DOWNLOADS and REQ-CODE-MARKER-LINKS.
