---
title: Index code links and test declarations from grammar events
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-dnjcjs
  - mara-bgtvwt
created_at: 2026-12-28T16:34:12Z
---

Build the pure marker and declaration indexes from supplied comment, syntax, attribute, test and namespace captures. Preserve spelling, basic scanning, line ownership and diagnostic order. Avoid loading grammars for unrelated operations.

Mara items: REQ-CODE-MARKER-LINKS, REQ-TEST-DECLARATIONS, ADR-OWN-TEST-QUERIES, ADR-OWN-TAGS-QUERIES, ADR-COMMENT-MARKERS-NOT-SCIP.

Check in disposable projects. Compare declaration and marker inventories for all languages, comment prefixes, attribute and line boundaries, malformed markers and unparsed source. Exercise ambiguity and lazy grammar cases. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Digests (from mara-4q8znw)

The streams use `KeyHasher` of `blood/engine/digest.blood`: `new(kind, version)`, then `bytes` (an eight-byte length, the lowest byte first, and the bytes), `digest` (32 raw bytes), `optional` (a byte 1 and the digest, or a byte 0), `u32` (four raw bytes) and `u64` (a part of eight bytes after its length).

- `language_key` and `marker_key` exist. Pass `Language.grammar_key()` only when the grammar scans the file, and `.None` at the basic level. A file whose parse failed keeps the key of the grammar level. When a grammar is dropped, all files of its language get the key of the basic level. In both cases the file fell back.
- Code layer key: `new("mara code layer", 2)`, then for each code file in the byte order of the paths `bytes` path, `digest` marker key and `u32` 1 when it fell back, otherwise 0. No number of files.
- Code links key: `new("mara code links", 2)`, `digest` snapshot key, `digest` layer key.
- `dev verify digest` compares both rules with Rust. When the Blood code exists, make the probe call it. `SCANNER_VERSION` is in `digest.blood`.
