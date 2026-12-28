---
title: Preserve Unicode comparisons and byte offsets in Blood
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
  - mara-kmkkvf
discovered_from: mara-kmkkvf
created_at: 2026-12-28T17:59:35Z
---

Provide the three distinct operations for search words, folded facts and Markdown labels. Share Unicode white space, label and MID handling. Include licensed data and deterministic regeneration from checked sources. Preserve all original byte spans.

Mara items: ADR-PORT-TEXT, ADR-PORT-ENGINE, REQ-SOURCE-IS-PUBLISHED-FORM, REQ-SEARCH-ITEMS-AND-NARRATIVE, ADR-MARKDOWN-NATIVE-ITEMS.

Checks: Check the Unicode 18 conformance records, all scalar values in context, final sigma, composed and decomposed text, U+1DF95 and ß against SS, and the original source ranges. Require native and WebAssembly agreement, cacheable tests and stable work counts. Make mara-3dby9k check the actual Markdown link and footnote.
