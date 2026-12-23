---
title: Index Apex declarations and comment markers
status: done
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
closed_at: 2026-12-23T15:39:16Z
---

Cover `.cls`, `.trigger` and anonymous `.apex` scripts like the Salesforce deployment checks. Resolve classes, methods, triggers and file-level checks.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Check annotations, overloaded methods, `//` in strings and a marker above a trigger.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `mara code add apex` pins tree-sitter-sfapex 3.0.2 with the query of mara-4aak1p at commit 626d564 and reads `**/*.cls`, `**/*.trigger` and `**/*.apex`.
- [Apex files](../../docs/code.mara.md#apex-files) lists which declarations own markers and which leave them to the type or file around them.
- `apex::owns_markers_in_classes_triggers_and_scripts` now pins the grammar through `code add`.
- In a fresh project with the real hosts, `code add`, `get`, `relation list` and `project validate` gave the documented results. Without the cached grammar, `get` fell back to the line with a diagnostic, and `code add` restored the cache.
- `adds_each_catalog_language_from_its_real_repository` passed for every catalog language.

Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, ADR-OWN-TAGS-QUERIES.

## Decisions made

- The catalog names the `.wasm` at the commit of the npm package, because the project publishes no release on GitHub.
- `code add` includes `.cls`, `.trigger` and `.apex`. Properties, fields and enum constants are no declarations.
