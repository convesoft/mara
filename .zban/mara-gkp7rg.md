---
title: Index code links and test declarations from grammar events
status: todo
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
