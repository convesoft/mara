---
title: Index Bash and POSIX sh declarations and comment markers
status: done
type: feature
priority: critical
tags:
  - p0
  - shell
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-8dxxg2
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T11:18:40Z
---

Cover `.bash`, `.sh` and explicitly included extensionless scripts with both function syntaxes. Exercise an existing `[code.languages.shell]` configuration like Interbot’s.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Check file-level smoke checks, comments above functions, quoted `#` and here-document bodies.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- The catalog has `shell`: tree-sitter-bash 0.25.1 and `queries/shell/tags.scm` at the commit of #217, with `sh`, `bash` and `#`.
- `mara code add shell` fetched and pinned both from their real hosts, in a project that already declared `[code.languages.shell]` with `scripts/**/*.sh` as Interbot does, and in a fresh one. `relation list` and `get` named the file for a smoke check and the function for a marker above it. Lookalikes in a string and a here-document gave no link. Without the cached grammar, the same commands named lines and reported `unavailable-grammar`.
- `crates/mara/tests/code/shell.rs` covers this offline. The ignored test over the real repositories has a shell sample.
- The supported forms are in "Shell scripts" of `docs/code.mara.md`.
- Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, ADR-OWN-TAGS-QUERIES.

## Decisions made

- One language `shell` covers Bash and POSIX sh, as existing configurations name it. The catalog has no `bash` entry.
- A project lists scripts without an extension itself. Mara reads no `#!` line to find them.
