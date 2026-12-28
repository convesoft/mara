---
title: Specify shared JSON and Unicode behavior before integrating the Blood readers
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
discovered_from: mara-3kesx7
created_at: 2026-12-28T17:57:03Z
closed_at: 2026-12-28T18:03:10Z
---

Choose how Blood preserves the JSON values, encoded byte counts, character equivalence and source offsets that the hosts and engine share. Record what works unchanged from the Blood release and where a compatibility layer is necessary. Give each shared implementation one owner and a reusable check.

Mara items: ADR-PORT-ENGINE, ADR-PORT-PARITY, ADR-PORT-BASELINE, ADR-PORT-TOOLS, REQ-BOUNDED-PAGES, REQ-SEARCH-ITEMS-AND-NARRATIVE, ADR-MARKDOWN-NATIVE-ITEMS and REQ-CLI-MCP-PARITY.

Check the pinned Rust programs against Blood 0.0.25, including invalid input, distinct JSON escaping conventions and Unicode case and normalization records. Require a real Markdown control where a lost fold changes a link. Prove the decision edits with both verification comparisons. Leave production tests and integration to the implementation issues.

**Decisions** ADR-PORT-JSON assigns one value reader to mara-31djh2 and keeps the engine's encoded lengths with paging. ADR-PORT-TEXT assigns full folding, per-word lowercase and the lowercase-then-NFC form for facts to mara-b0dx9q. These are shared contracts for implementation. No production credit is claimed here.

**Proof** The trial compared the pinned Rust reader to a pure Blood adapter on 24,697 JSON inputs including 10,343 refusals. All 99,844 lines agreed. Re-encoding 1,398 engine texts and 25 MCP messages preserved the bytes. The Unicode comparison covered all scalar values in eight contexts and 244,365 additional records, with no difference native or wasm. On a two-reference input the lead ran the Rust event reader and the streaming parser. A link and a footnote to SS were lost for U+1DF95 and retained for ß. Keep the two examples in the real Markdown suite.

**Rejected** Using the default Blood JSON reader and writer together changed 18,009 comparison lines. Of those, 1,610 were for engine objects and their sizes. One escape convention for both writers changed nine texts. Simple folding alone lost the references. The implementation issues require those same controls. On a disposable copy, `dev checks` passed 1,110 nextest and 220 Vitest cases, the enforcement map was clear and both revision comparisons were complete, with 1,282 tests before and after.
