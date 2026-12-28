---
title: Preserve output encoding, page limits and cursors
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
  - mara-31djh2
created_at: 2026-12-28T16:33:02Z
---

Port JSON representation, text rendering and byte-limited paging for already typed results. Preserve escaping, limits, cursor integrity and diagnostic ordering. Make rendering composable with CLI and tool output.

Mara items: REQ-BOUNDED-PAGES, REQ-PAGE-LIMITS, ADR-GENERATED-JSON-IO, REQ-OUTPUT-FILE.

Check in disposable projects. Check exact bytes, first and last pages, stale and damaged cursors, multibyte boundaries, one too-large record, empty outputs and total limits using the reference tests. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Compare the exact JSON encoding used by each channel. CLI backspace and form feed require six-byte Unicode escapes, including when accounting for a page.
