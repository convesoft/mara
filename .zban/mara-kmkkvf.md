---
title: Specify shared JSON and Unicode behavior before integrating the Blood readers
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
discovered_from: mara-3kesx7
created_at: 2026-12-28T17:57:03Z
---

Choose how Blood preserves the JSON values, encoded byte counts, character equivalence and source offsets that the hosts and engine share. Record what works unchanged from the Blood release and where a compatibility layer is necessary. Give each shared implementation one owner and a reusable check.

Mara items: ADR-PORT-ENGINE, ADR-PORT-PARITY, ADR-PORT-BASELINE, ADR-PORT-TOOLS, REQ-BOUNDED-PAGES, REQ-SEARCH-ITEMS-AND-NARRATIVE, ADR-MARKDOWN-NATIVE-ITEMS and REQ-CLI-MCP-PARITY.

Check the pinned Rust programs against Blood 0.0.25, including invalid input, distinct JSON escaping conventions and Unicode case and normalization records. Require a real Markdown control where a lost fold changes a link. Prove the decision edits with both verification comparisons. Leave production tests and integration to the implementation issues.
