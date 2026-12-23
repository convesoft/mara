---
title: Index Apex declarations and comment markers
status: todo
type: feature
priority: high
tags:
  - p1
  - apex
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-4aak1p
created_at: 2026-12-22T19:20:44Z
---

Cover `.cls`, `.trigger` and anonymous `.apex` scripts like the Salesforce deployment checks. Resolve classes, methods, triggers and file-level checks.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Check annotations, overloaded methods, `//` in strings and a marker above a trigger.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.
