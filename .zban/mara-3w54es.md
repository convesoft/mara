---
title: Check the catalog and grammar fixtures through the Blood executable
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-dg1fdv
  - mara-35a75w
discovered_from: mara-ms0djk
created_at: 2026-12-28T19:40:35Z
---

Prove the five mara::code cases of mara-ms0djk that inspect only the repository or a test helper. Keep those checks intact, including the Git history of replaced pins. Add companion checks that exercise the real candidate on the same fixtures, with a matching row for every original contract. A test of the helper alone gives the executable no credit.

Mara items: ADR-PORT-PROOF, ADR-PORT-GRAMMARS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-CATALOG-LISTS-REPLACED-PINS.

Check all fixture pins, every replaced checksum and the language table against the catalog built into the candidate. Exercise real downloads on the counting fixture and observe a live grammar task followed by its end. Check wrong pins, missing languages, duplicate requests and stale task observations with controlled failures. Demonstrate that removing the executable makes the companion cases fail. Run the existing tests unchanged, the corresponding Blood evidence and dev checks in disposable copies.
