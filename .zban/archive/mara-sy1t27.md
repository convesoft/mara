---
title: Index HTML declarations and comment markers
status: done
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
closed_at: 2026-12-23T19:02:04Z
---

Cover `.html` templates with markers in `<!-- … -->` comments above elements. Define ownership for repeated siblings and nested elements.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Check closing delimiters, attribute values and literal text in script and style bodies. Preserve unrelated markup through a marker rename.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `mara code add html` pins tree-sitter-html 0.23.2 with the tags query of mara-sq9wma at f1c786f, and indexes `**/*.html`.
- [Code links](../../docs/code.mara.md) lists HTML with the built-in languages, and its section stands with theirs.
- `adds_each_catalog_language_from_its_real_repository` downloads HTML too. It passed for every language.
- Checked by hand in a disposable project with an empty cache: the download, the pin, a second run from the cache, owners in `relation list` and `get`, marker-like text in an attribute value and a script, a rename that changed only the IDs, and the refusal and fallback without the grammar.

## Decisions made

- Only the extension `html`. A project adds a pattern for others, such as `.htm`, to `include`.
