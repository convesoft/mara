---
title: Index Go declarations and comment markers
status: done
type: feature
priority: high
tags:
  - p1
  - go
  - indexing
parent: mara-yp4pek
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T11:15:04Z
---

Cover `.go` files including `_test.go`. Resolve types, functions and receiver methods in a project already configured for basic Go scans.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Distinguish identical method names on different receiver types. Check raw strings and package comments.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

`mara code add go` pins the official tree-sitter-go 0.25.0 release from the catalog. A type, a function and a method own the markers on them, also in `_test.go` files. The supported forms are in docs/code.mara.md.

- The CLI tests in crates/mara/tests/code/go.rs cover a package comment, a raw string, a type group, methods of one name on two receivers, an alias, a constant and the fallback without a cached grammar.
- The ignored catalog test fetched each language from its real repository. A disposable lean project went from the basic level through `code add go`, `relation list` and `get`, then lost and refetched the grammar.

## Decisions made

- `//` is the only comment prefix of Go. gofmt puts no `*` before the lines of a block comment, and `*` starts dereferences.
- Methods of the same name share a declaration name, as in the other languages. Their lines and the content that `get` returns tell them apart.
- Aliases, constants and variables own no marker, because the `tags.scm` of the release does not define them.
