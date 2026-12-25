---
title: Hold the rules that several engine modules share once
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:15:30Z
---

Goal: the rules and helpers that two or more modules of the engine each compute for themselves exist once, and the engine accepts, refuses, reads and writes exactly what it does today.

This is the third and last part of the engine's merge pass in the slop audit. The parts before it are pull requests 385, 386 and 387. The unit has 22 findings, which touch `authoring`, `validation`, `facts`, `schema`, `document`, `snapshot`, `read`, `write`, `fix`, `code` and `program`.

- [ ] Merge the duplicates in product code: lists of names in messages, the body text and row value rules, the item summary, the type of an item, the path of an item, the offset after splices, the relative path walk, the form of an ID, the components of a graph and the path scope.
- [ ] Merge the test helpers that build a schema and a snapshot.
- [ ] Show with both builds that replies and written files are equal, for writes that succeed and writes that are refused.
- [ ] Show that a named test fails when each shared function is broken.

Contracts: REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-EDIT-RELATIONS, REQ-CODE-MARKER-LINKS, REQ-SCHEMA-DEFINES-VOCABULARY, REQ-SEARCH-ITEMS-AND-NARRATIVE. None of them changes.
