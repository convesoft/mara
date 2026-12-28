---
title: Record when an interrupted conversion owes no inverse links
status: todo
type: task
tags:
  - blood
  - maintainer
parent: mara-2h3wx1
discovered_from: mara-9014t6
created_at: 2026-12-28T18:51:41Z
---

The approval in mara-9014t6 covers pending inverse links. It does not settle a conversion with none. On the exact pinned reference/cases.mjs convert input, stop before docs/b.mara.md. Repeat with :required_by: REQ-B added to A. All surviving file bytes agree after a handled failure or removal of the temporary file. Uninterrupted results disagree in B. With no record, accepting the old state can silently drop a link and refusing it also prevents a valid Blood rerun.

**Recommendation** Authorize a completeness statement for a multi-document conversion with no pending rows, in the existing version 1 report and returned entries. Attach it to the existing project name omission when present, preserving that message and every original entry. If there is no suitable entry, add a separate one. Do not mark an ambiguous older partial project as complete. The unmodified reference convert case will show a report byte and command result difference. Keep the 18-entry mapping and corpus count assertions. A separate new entry on every project would fail both. Never drop prior entries if an intervening edit invalidates a pending link. Refuse an unverifiable replay before writing, with instructions for restoring the source. Keep all existing report keys, version, file order, unrelated bytes and safety checks.

Mara items: ADR-CONVERSION-RERUN, ADR-CONVERSION-REPORT-FILE, REQ-CONVERT-DIRECTIVE-CORPUS, ADR-PORT-PARITY, ADR-NO-MUTATION-JOURNAL, REQ-INTERRUPTED-EDIT-LOSES-NOTHING.

- [ ] Decide whether to permit that statement when there are no pending links, including the identified reference difference.
- [ ] Check the unchanged mapping, corpus and pairs, including repeated stops, no project name, existing history, changed sources and no report. Keep every original test.
