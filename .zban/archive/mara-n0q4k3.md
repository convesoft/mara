---
title: Exported facts clamp a line number above 2,147,483,647
status: cancelled
type: bug
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-y4asgm
created_at: 2026-11-16T15:20:03Z
closed_at: 2026-12-13T20:05:31Z
---

Goal: a fact's line number is the document's line number, also beyond the signed 32-bit range, or the document is refused.

Context: found by the review of mara-y4asgm at `8511215` by inspection and rated exotic, so it went to the backlog under the maintainer's rules of 2026-11-15. Nothing here starts without the maintainer. `crates/mara-engine/src/facts.rs:115` silently clamps locations above `i32::MAX`. A document with over 2,147,483,647 lines can fit within the documented byte limit (4 GiB) but export an incorrect anchor or edge line. Not exercised at that size.

- [ ] Either refuse such a document or state the limit in DES-FACT-BRIDGE

## Reasons for Cancelling

No observed corpus approaches the signed line-number ceiling. Retain the known clamping case here and reconsider before supporting documents with more than 2,147,483,647 lines.
