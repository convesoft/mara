---
title: Avoid revalidating an entire document per renamed mention
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-p6kr7w
created_at: 2026-12-15T20:32:48Z
---

In a lean project, create GOAL-ONE in `docs/a.mara.md`. Replace both instances of MID below with the MID from `get GOAL-ONE`. Write 8,000 copies of the paragraph to `docs/b.mara.md`, each followed by a blank line (two LF bytes).

```markdown
[GOAL-ONE](a.mara.md#MID "Detail") [untouched](a.mara.md#MID)
```

Run `item rename GOAL-ONE GOAL-TWO`, then `item rename GOAL-TWO GOAL-ONE`. The edits are correct. At 0968df19, the incoming-edge loop in `crates/mara-engine/src/relink.rs` calls `text(snapshot, edge.document)` for every rewritten label. Each call passes the whole file to `std::str::from_utf8`. By inspection, each rename validates 8,000 × 872,000 = 6,976,000,000 bytes. Doubling the paragraph count quadruples this work.

The PR #164 worker measured 2.62× CPU time per doubling with all hub mention labels set to the old ID. The existing hub spreads relations across files of 100 sources and uses free labels in the growing document, so rename skips those mentions.

- [ ] Validate UTF-8 at most once per affected document while planning label edits. Avoid copying the document per mention. Preserve invalid-UTF-8 refusal, conflict checks and write order.
- [ ] Round-trip the rename through the CLI with inline and shared reference links, free labels and non-ASCII text. Check that only the ID row and matching labels change, preserving MIDs, destinations, queries, titles and reference syntax. Compare both restored files byte for byte.
- [ ] Count validation work as matching mentions grow in one document and catch repeated full-file scans. Exercise that case in the existing CPU scaling test at 1×, 4× and 16× with the 2.3× limit per doubling. Keep all existing hub cases and checks.

See REQ-RENAME-ID, REQ-MINIMAL-REWRITE, REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING, ADR-MENTIONS-BEFORE-ID-ROW and ADR-SCALING-CPU-TIME.
