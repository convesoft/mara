---
title: Preserve metadata tables across relation add and remove
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-560e3c
created_at: 2026-12-15T21:02:16Z
---

Independent Neon High review found these CLI and MCP defects. CLI probes reproduced padding loss, unsafe promotion and repeated-row refusals at 8a5880c after the initial report at c832fb5.

## Reproduce

Create TERM-NEXT then TERM-GUIDE in one engineering document. Use the source MID when Guide lacks an ID row.

- End Guide’s table with `| Status | Draft |` or `| Broken |` followed by two spaces and a tab. `relation add TERM-GUIDE supersedes TERM-NEXT` moves the padding to the new row. `relation remove TERM-GUIDE supersedes TERM-NEXT` loses it.
- Remove a Supersedes header above Type at unterminated EOF. Type inherits the deleted row’s indent and padding and the file gains a newline. With an intervening malformed row, Type moves ahead of it.
- Substitute TERM-NEXT’s MID below. Removal drops the extra cell and shrinks the delimiter. Broken’s link stops parsing despite unchanged bytes. Widening from two columns to three can invent a link.

```markdown
| Supersedes | [TERM-NEXT](#MID) | extra |
| --- | --- | --- |
| Broken |  | [lost](https://example.com) |
| Type | Term |
```

Removal wrongly reports a repeat next to the header for matches in the header and first row. At unterminated EOF, adjacent trailing matches and matches separated by Type (header, Type, match) fail the same way.

## Acceptance for 0.4.0

- [ ] Append one canonical row after the last physical row. Keep duplicate-add, missing-relation, inverse-name and schema checks.
- [ ] Remove all rows matching the forward relation and target MID, including stale link text or paths. Refuse the whole edit if any match has extra cells, promotion would skip or move a malformed row, or the promoted row cannot safely use the original delimiter width. Give an actionable error and leave every project file byte-identical.
- [ ] Preserve surviving rows in order, including unrelated malformed and extra-cell rows and their diagnostics. Keep indentation, padding, delimiter width and alignment, line endings, final newline presence and table/body boundary. Before writing, parse the result and verify all expected rows, body content and resolved references.
- [ ] Round-trip through CLI and stdio MCP with LF, CRLF and CR, with and without a final newline. Compare results, bytes and diagnostics, including mixed safe and unsafe matches.
- [ ] Check work counters and the existing 2.3× CPU limit per doubling on large contiguous and separated runs of matches.
- [ ] Update the authoring docs and record the delegated triage decision. Reject deleting extra cells because they may contain user data.

Reuse the item-update helpers from #165 where applicable (`write::padded_end`, `add_row_at`, `remove_rows`, `Expect::Rows`, `copied_row`). Leave conversion, project fix and item move unchanged.

See REQ-EDIT-RELATIONS, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-INVALID-ROWS-REPORTED, REQ-CLI-MCP-PARITY, ADR-READ-BACK-EVERY-EDIT, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.
