---
title: Index YAML declarations and comment markers
status: in-progress
type: feature
priority: critical
tags:
  - p0
  - yaml
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-735eer
created_at: 2026-12-22T19:20:44Z
---

Cover `.yml` and `.yaml`. Resolve markers above GitHub Actions job keys and named steps, including steps with a multiline `run` value.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Distinguish a real YAML comment from `#` in quoted scalars and shell text inside block scalars. Exercise repeated keys in separate documents.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.
