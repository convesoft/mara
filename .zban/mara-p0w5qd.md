---
title: Return nodes, item lists and search pages from the snapshot
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-k9aje2
  - mara-w3a0nv
created_at: 2026-12-28T16:34:12Z
---

Implement the pure get, list, relation and search operations. Preserve Unicode, positions in original text, ranking, fuzzy matching, filters, source order and paging.

Mara items: REQ-READ-NODE, REQ-DIRECT-NEIGHBOURS, REQ-LIST-ITEMS, REQ-SEARCH-ITEMS-AND-NARRATIVE, REQ-SEARCH-RANKING, REQ-TYPO-TOLERANT-SEARCH, REQ-BOUNDED-PAGES.

Check in disposable projects. Drive every reads case, Unicode offsets, repeated searches, fuzzy ranking, pages and bounds. Compare to independent slow search and check cold and warm work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Return `schema list` and `schema get` here too, on the CLI and MCP (REQ-SCHEMA-INSPECTION). mara-dnjcjs reads the schema and has the declarations and lookups, but not this output, which needs the JSON writer and paging.

## Digests (from mara-4q8znw)

`read_key(layer, operation, parts, diagnostics)` and `schema_layer_key` are in `blood/engine/digest.blood` and compared with Rust. Every part below is followed by the diagnostics that the result carries, all of them and not only those that a page shows, in the order of path and then line, where equal places keep the order in which they were found. The key holds their code, path, line and message. Leaving them out lets a stale cursor pass. The callers pass:

- `get` of an item, a narrative unit or a document: the snapshot key, the address as given, and the diagnostics of the inventory, which lists no code here.
- `get` of code: the layer is the marker key of the scanned file, also when its scan fell back to the basic level, or the hash of its contents when no scan was made: at the basic level, with an unavailable grammar and after an abandoned parse. The part is the path, or `<path>:<line>` with the line as a plain number. The diagnostics are those of the directories on the way to the file, then those of its grammar or its scan, sorted together. No document is read, so the inventory of documents gives none.
- `item list`: the snapshot key and the parts of `Filters::key_parts`: for `type`, `field`, `relation`, `path` and `id` in this order `<name>=<number>`, then the normalized values in byte order, each once, and the diagnostics of the inventory without code.
- `search`: the snapshot key, the number of the query's words in decimal digits, the words in byte order, each once, the parts of the filters, and the diagnostics of the inventory without code.
- `relation list`: the code links key when code was read, otherwise the snapshot key, then the address and the relations asked for, normalized, in byte order and each once. The diagnostics are those of the inventory with the code files listed, then those of the scan of code, sorted together. The CLI and MCP always read code here.
- `schema list` has no part, and `schema get` the normalized name. Both have the schema layer key and no diagnostics.
