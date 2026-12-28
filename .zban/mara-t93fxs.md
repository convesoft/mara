---
title: Plan exact item and relation edits in memory
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-k9aje2
  - mara-0ysf4j
created_at: 2026-12-28T16:34:12Z
---

Port create, update, delete and relation operations. Preserve headings, front matter, references, prose, formatting and raw bytes. Generate identities using host inputs. Reparse and compare each proposed edit before admission. Keep the known Unicode deletion case visible in mara-ry0jzx.

Mara items: REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-DELETE-ITEM, REQ-EDIT-RELATIONS, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, ADR-READ-BACK-EVERY-EDIT.

Check in disposable projects. Compare all original authoring and relation tests, full trial successes and refusals, every input line ending and deliberately wrong in-memory edits. Reread, compare unrelated bytes and retain every refusal. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-SPANS. Check the original parse and reread the result before committing an edit. Without the second check the trial accepted 519 changes Rust refused.

Apply ADR-PORT-REFERENCE-DEFECTS. Prove successful deletion across two-, three- and four-byte final characters with no final newline, LF and CRLF, unrelated prose and following items. Compare exact remaining bytes and preserve all deletion refusals. Keep the Rust panic reproduction separate.
