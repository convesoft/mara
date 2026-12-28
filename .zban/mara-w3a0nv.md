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

## Cursors (from mara-4q8znw)

A cursor is the text of the result's key, a `.` and the offset in decimal digits. Split at the first `.` and read the key with `Digest.from_hex` of `blood/engine/digest.blood`, which refuses capitals and any other length. The offset has at least one digit and only digits: refuse a sign and a number past the host's `usize`, and take leading zeros, as Rust does. Port `paging::tests::reads_back_the_cursors_it_writes` here. Compare the key with that of the current result before you use the offset. The budget of a page counts the longest offset of the host, which is shorter in the 32-bit browser module.
