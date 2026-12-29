---
title: Build the linked project snapshot from memory
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3dby9k
  - mara-dnjcjs
  - mara-gkp7rg
  - mara-4q8znw
created_at: 2026-12-28T16:34:12Z
---

Join parsed documents, schema, metadata and code captures by stable identity. Build deterministic indexes, mentions, attachments, forward and reverse edges and content revisions. Preserve partial state and diagnostic order.

Mara items: REQ-STABLE-IDENTITY, REQ-DIRECT-NEIGHBOURS, REQ-LEAN-LINK-IDENTITY, REQ-WORK-FOLLOWS-CHANGE, ADR-CONTENT-KEYED-VALUES.

Check in disposable projects. Compare snapshot tests, reference projects, duplicate IDs and anchors, escaped references, cyclic links and a moved document. Check content revisions, counters and scaling. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Digests (from mara-4q8znw)

The streams use `KeyHasher` of `blood/engine/digest.blood`: `new(kind, version)`, then `bytes` (an eight-byte length, the lowest byte first, and the bytes), `digest` (32 raw bytes), `optional` (a byte 1 and the digest, or a byte 0), `u32` (four raw bytes) and `u64` (a part of eight bytes after its length).

- Snapshot key: `new("mara document snapshot", 2)`, `optional` configuration hash, `optional` schema hash, then for each document in the byte order of the paths `bytes` path, `u32` parser version (17) and `digest` of the file. No number of documents. `dev verify digest` compares this rule with Rust. When the Blood code exists, make the probe call it.
- `revision`: the text of `Digest.of_bytes` of the item's region, without a kind or a length.
- `content_revision`: the same of the region's text after its links' paths are replaced, as `Snapshot::content_revision` does. In a document that is not UTF-8 it equals `revision`.
