---
title: Preserve metadata tables across item updates
status: done
type: bug
priority: high
parent: mara-qzp1gd
related:
  - mara-ytn283
discovered_from: mara-w0xasr
created_at: 2026-11-15T15:42:18Z
closed_at: 2026-12-15T20:14:44Z
---

`item update` must preserve every untargeted metadata row. The independent Neon High review confirmed that CLI and MCP both move rows out of the table and misplace padding. This blocks stable 0.4.0. Body boundaries belong to mara-954mmz.

## Data loss at 7ee93a2

In a disposable engineering project, run `mara item create term docs/term.mara.md --title Guide --field status=draft --body 'Details.'`. Replace everything after the Status line with `| Broken |` on the next line. Leave no body or Aliases rows.

`mara item update TERM-GUIDE --clear-field aliases --body 'Added body.'` exits 0 and moves `| Broken |` below the new body text. `mara project validate` loses `malformed-row` and passes. Repeating the update deletes the row. The same happens with `--field status=accepted` in place of the clear on CRLF without a final newline. With `--body` alone the malformed row stays in the table.

Instead, end the table at `| Status | Draft |` with three trailing spaces. Adding the body alone moves those spaces onto the body. With the original body present, the project validates but `--field aliases=New` moves the spaces onto the new row.

## Original refusal from mara-w0xasr

```markdown
| Owner | Ann |
| --- | --- |
| Owner | Bob |
| Type | Note |
```

`mara item update NOTE-ALPHA --clear-field owner` exits 1 with `invalid-item`, "the changes of this update overlap in the item's table", and changes nothing. Promoting the second Owner row into the header overlaps its removal.

- [x] Clear every row of an optional field. Remove a leading run in one splice that promotes the first surviving row. Extend the clearing test in `crates/mara/tests/authoring/update.rs` with two leading Aliases rows, mixed leading and later removals, and setting the promoted row in the same request. Keep the header delimiter even when only Type remains.
- [x] Clear or shrink repeated trailing rows without a final newline, with and without appending a body. Append new rows after the physical end of the surviving table, including malformed rows, then append any new body. Preserve untargeted rows, their diagnostics, indentation, formatting, trailing spaces, LF or CRLF and final newline presence.
- [x] Read back the exact rows and body expected after each update, including every row covered by a single splice. Avoid broad unchecked replacements. Refuse ambiguous edits before writing and leave every file byte-identical.
- [x] Exercise real CLI and MCP updates, reads and validation. Compare bytes, diagnostics and results. An identical retry must change no bytes and return an empty file list.
- [x] Eliminate quadratic `removed.contains` scans in `crates/mara-engine/src/authoring/update.rs`. Check work counters and near-linear scaling as the number of repeated rows cleared or trimmed grows.

## mara-ytn283

The delegated decision keeps `--clear-field` limited to declared optional fields. An absent optional field is a no-op.

- [x] Explain in `docs/authoring/index.mara.md#single-file-write-requests-and-results` and the agent guide that undeclared rows require hand edits. Preserve existing refusals. Do not suggest `relation remove` for inverse keys or relations whose source type excludes this item.

See REQ-UPDATE-ITEM, REQ-INVALID-ROWS-REPORTED, REQ-AGENT-GUIDE, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-CLI-MCP-PARITY, ADR-READ-BACK-EVERY-EDIT, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.

## Summary of Changes

- Reproduced the lost malformed row and padding, overlapping removals and incorrect relation hints on the base branch.
- Match repeated rows in one pass, remove adjacent runs together and append at the physical end of the surviving table. Check every row in source order and verify the table boundary on read-back.
- Added byte, diagnostic and retry checks through the CLI and stdio MCP. The independent probes, fast and full local checks, schema and project validation, and zban check passed. The full run includes work counts and CPU scaling for clearing and trimming repeated rows.

## Decisions made

- Keep clearing limited to declared optional fields. An absent field changes nothing. Undeclared rows require hand edits. Suggest a relation command only for a forward relation allowed on the source type.
- Preserve the original delimiter and promote the first surviving row with its formatting. Refuse removal if it would discard extra cells, skip a malformed row during promotion or change the meaning of an untouched reference.
- Keep trailing spaces and tabs with the physical row. Refuse to replace an adjacent body block that is also reported as a malformed row.
