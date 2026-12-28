---
title: Convert legacy directive projects without losing user bytes
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-t93fxs
  - mara-ms0djk
  - mara-9014t6
  - mara-mfsjz3
created_at: 2026-12-28T16:34:12Z
---

Port conversion discovery, mapping, generated Markdown, reports and repeat handling. Share plan validation and the prescribed write order, including report placement and refusal rules.

Mara items: ADR-PORT-REPLAY, REQ-CONVERT-DIRECTIVE-CORPUS, ADR-CONVERSION-RERUN, ADR-CONVERSION-REPORT-FILE, ADR-NO-CONVERTER-SCALING, REQ-REFUSED-EDIT-CHANGES-NOTHING.

Check in disposable projects. Compare the original conversion corpus and every reference byte. Run interruption and rerun checks. Exercise documented performance limits. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Read back each converted document with the Blood parser as well as the existing Rust oracle. Compare the original 136 items by MID, ID, path, title, status, every field and every relation target. Include the remaining mapping, report, stop, link and mention cases in .audit/blood-contracts.tsv. Check that removing an optional value or relation is detected.

Apply ADR-PORT-REFERENCE-DEFECTS to mara-h4d8y8. Two of 24 Rust reruns lost the inverse relation when stopped at the second document. Require all 24 Blood reruns to match the uninterrupted conversion including the relation, report, schema and configuration. Keep Rust unchanged.

Before replacing a source that would lose a pending inverse assertion, preserve it in the existing version 1 report. Only these entries may change the report bytes and successful result. Check the two paired cases, all 24 stops, cycles, duplicate assertions, repeated stops, generated MIDs and intervening edits. Verify order and both identities before replay. Check ambiguous legacy recovery refuses before writing with restore instructions and no invented or lost link. Require identical final documents, schema and configuration. Preserve the reference fixtures.

Do not ship an extra statement when there are no pending links until the separate maintainer decision. Preserve all earlier report entries and refuse an unsafe replay. See mara-mfsjz3.
