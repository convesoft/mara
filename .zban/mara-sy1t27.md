---
title: Index HTML declarations and comment markers
status: todo
type: feature
tags:
  - p2
  - html
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-sq9wma
related:
  - mara-yfwz0n
created_at: 2026-12-22T19:20:44Z
---

Cover `.html` templates with markers in `<!-- … -->` comments above elements. Define ownership for repeated siblings and nested elements.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check closing delimiters, attribute values and literal text in script and style bodies. Preserve unrelated markup through a marker rename.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.
