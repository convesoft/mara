---
title: Index Lean 4 declarations and comment markers
status: done
type: feature
tags:
  - p2
  - lean
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-hpnvyv
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T13:15:05Z
---

Cover `.lean` namespaces, definitions and theorems like those in Increment’s statechart tooling.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Check nested comments, documentation comments and identical local names in different namespaces.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `mara code add lean` pins tree-sitter-lean-lazy and Mara's tags query at `3905d2f`, the merge of mara-hpnvyv, and includes `**/*.lean`.
- `docs/code.mara.md` lists the supported forms, what owns a marker and the limits.
- Proof: `pnpm run checks` and the ignored test `adds_each_catalog_language_from_its_real_repository`. In a fresh lean project, `mara code add lean` fetched both files from GitHub, and a second run took them from the cache. `relation list` and `get` gave the owner of markers in a nested comment and above a theorem with the same name in another namespace. A marker in a documentation comment and one in a string gave no link. Without the cached grammar, the markers fell back to lines with `unavailable-grammar`.
- The tests of `crates/mara/tests/template` wait up to 60 seconds for a grammar to load, as those of `tests/code` do. A debug build takes 7.2 seconds of CPU to load the bash grammar, so the Bats test passed the limit of 10 seconds in two of two full check runs on a busy machine.

Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, ADR-LEAN-LAZY-GRAMMAR, ADR-OWN-TAGS-QUERIES.

## Decisions made

- The language's version is `0.1.0-f5ff94e`, the version in the grammar's source and its commit, because the grammar has no release.
