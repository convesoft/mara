---
title: Index QML declarations and comment markers
status: draft
type: feature
priority: low
tags:
  - p3
  - qml
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-4pqr6m
  - mara-wf8ty3
created_at: 2026-12-22T19:20:45Z
---

Cover `.qml` components, properties, functions and handlers. Show ownership inside nested objects.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check repeated property names across components and comment-like text inside bindings.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-ADD-DOWNLOADS and REQ-CODE-MARKER-LINKS.
