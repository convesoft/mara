---
title: Index Soufflé Datalog declarations and comment markers
status: cancelled
type: feature
tags:
  - p2
  - souffle
  - indexing
blocked_by:
  - mara-pmjt08
related:
  - mara-yp4pek
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T10:34:21Z
---

Resolve mara-pmjt08 before indexing project rule programs. Honor its scope for `.dl` files and document how program identity, validation and code links interact.

- [ ] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [ ] Show the marker’s owner through `get` and `relation list` in a disposable project. Exercise relation declarations, multiple clauses for one relation and comments inside quoted facts. Verify the approved behavior when code and rule globs overlap.
- [ ] Check fallback with a missing grammar and document the supported forms in [code links](../../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Reasons for Cancelling

The maintainer excluded Soufflé indexing from mara-yp4pek. See [the decision on rule programs](../../docs/code.mara.md#01M7BF6GSKJFB28V4HFVSED44G) and mara-pmjt08. No grammar or template changes are needed.
