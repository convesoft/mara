---
title: Preserve Unicode comparisons and byte offsets in Blood
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
  - mara-kmkkvf
discovered_from: mara-kmkkvf
created_at: 2026-12-28T17:59:35Z
closed_at: 2026-12-28T20:48:29Z
---

Provide the three distinct operations for search words, folded facts and Markdown labels. Share Unicode white space, label and MID handling. Include licensed data and deterministic regeneration from checked sources. Preserve all original byte spans.

Mara items: ADR-PORT-TEXT, ADR-PORT-ENGINE, REQ-SOURCE-IS-PUBLISHED-FORM, REQ-SEARCH-ITEMS-AND-NARRATIVE, ADR-MARKDOWN-NATIVE-ITEMS.

Checks: Check the Unicode 18 conformance records, all scalar values in context, final sigma, composed and decomposed text, U+1DF95 and ß against SS, and the original source ranges. Require native and WebAssembly agreement, cacheable tests and stable work counts. Make mara-3dby9k check the actual Markdown link and footnote.

## Verification

Run on 09f0fe81 in disposable copies, except where noted:

- `dev verify unicode`: 33 of 33 checks with the seeds 1, 7 and 20261228. The seeds 1 and 20261228 ran on the same sources just before that commit. Native Blood and WebAssembly without imports each gave the answers of Rust for all 1,112,064 scalar values in context, 100,855 texts of the Unicode 18 conformance records, 16,648 canonical pairs, 6,762 document lines, 60,000 random texts and 65 examples.
- The seven planted faults and the changed fold of U+1DF95 each failed the tests of `textnorm`. The rescan failed only the work count test.
- `node scripts/unicode-tables.mjs --check`: exit 0 after a download into an empty cache, exit 1 with a changed table. For each of the six Unicode files, a changed download and a changed cached file gave exit 2 before any table was written, and the changed download was not kept (before that commit, with the same script).
- `dev blood test`: 25 of 25 cold, then 24 cached. The work count test reads the step counter and runs each time.
- `dev blood check`: passed. `dev verify blood`: 99 of 99.
- `dev checks`: passed with 1,110 nextest and 220 Vitest cases.

Ruled out: `str.lower`, `str.trim` and `std.text.fold_char` alone, which give other answers than Rust, and `std.text.with_capacity`, which stops Blood from caching a test.

Still open: mara-3dby9k must name the check of an actual Markdown link and footnote, `[a \u{1df95}]` and `[^\u{1df95}]` against definitions with `SS`.
