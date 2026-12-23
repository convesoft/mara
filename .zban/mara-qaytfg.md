---
title: Index CSS declarations and comment markers
status: in-progress
type: feature
tags:
  - p2
  - css
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-gk5jhq
related:
  - mara-yfwz0n
created_at: 2026-12-22T19:20:44Z
---

Cover `.css` rules and nested at-rules with `/* … */` markers. Show the owning selector or at-rule.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check closing delimiters, selector lists, nested blocks and comment-like content in string values. Preserve unrelated styles through a marker rename.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.
