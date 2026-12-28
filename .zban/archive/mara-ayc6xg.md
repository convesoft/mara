---
title: Convert legacy directive projects without losing user bytes
status: cancelled
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-t93fxs
  - mara-ms0djk
created_at: 2026-12-28T16:34:12Z
closed_at: 2026-12-28T19:09:42Z
---

Port conversion discovery, mapping, generated Markdown, reports and repeat handling. Share plan validation and the prescribed write order, including report placement and refusal rules.

Mara items: REQ-CONVERT-DIRECTIVE-CORPUS, ADR-CONVERSION-RERUN, ADR-CONVERSION-REPORT-FILE, ADR-NO-CONVERTER-SCALING, REQ-REFUSED-EDIT-CHANGES-NOTHING.

Check in disposable projects. Compare the original conversion corpus and every reference byte. Run interruption and rerun checks. Exercise documented performance limits. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Read back each converted document with the Blood parser as well as the existing Rust oracle. Compare the original 136 items by MID, ID, path, title, status, every field and every relation target. Include the remaining mapping, report, stop, link and mention cases in .audit/blood-contracts.tsv. Check that removing an optional value or relation is detected.

Apply ADR-PORT-REFERENCE-DEFECTS to mara-h4d8y8. Two of 24 Rust reruns lost the inverse relation when stopped at the second document. Require all 24 Blood reruns to match the uninterrupted conversion including the relation, report, schema and configuration. Keep Rust unchanged.

## Reasons for Cancelling

The maintainer kept project convert exclusively in Rust. ADR-PORT-CONVERSION cancels this Blood work and the replay design. The 22 original identities remain in the inventory as Rust obligations. mara-7j7vjx separates them from the Blood results and retains all shared assertions, including legacy refusals and reads of current-format projects. No conversion code or fallback is part of Blood.
