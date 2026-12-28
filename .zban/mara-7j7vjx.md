---
title: Account for the Rust-only converter in Blood evidence
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-35a75w
  - mara-0mn2dc
discovered_from: mara-0mn2dc
created_at: 2026-12-28T19:09:42Z
---

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Preserve each original test, assertion, reference case and the complete 415-entry inventory. The 22 identities owned by mara-ayc6xg require Rust results. The other 393 require Blood results. Keep accurate labels, source identities and independent checks of the reports for both. Never count Rust results as Blood passes.

Mara items: ADR-PORT-CONVERSION, ADR-PORT-CHECKS, ADR-PORT-PARITY, ADR-PORT-REPORTS, ADR-PORT-PROOF, ADR-PORT-HOSTS, REQ-CONVERT-DIRECTIVE-CORPUS, REQ-CLI-MCP-PARITY, REQ-REFUSED-EDIT-CHANGES-NOTHING.

- [ ] Run the complete unchanged Rust suites, including the ten unit, 28 integration and one performance tests for conversion. Report conversion separately. Run the Blood suites on every shared assertion. Prove missing, relabelled, duplicate and failed evidence fails closed. Keep the pinned Rust executable as the comparison and include subsequent changes.
- [ ] Keep all 322 raw CLI comparisons visible. Require the initial legacy validation in the convert case. Identify precisely the absent command, its tool, listings, host exports and guidance in each affected comparison. Fail on any extra change to status, file state, item, link, byte or unrelated text.
- [ ] Check the shared portions of MCP parity, prime, guide, selection, nested validation, init, no-network tests, daemon browser availability, Node and browser parity and client typing with real Blood builds. Exercise lookup of the absent command with no writes, and read a project produced by the Rust converter. Include controls showing that losing another tool, refusal, link or suite fails the gate.

Use real builds and disposable projects. No wrapper for invoking Rust from Blood, wholesale filtering of mixed cases, change to original expectations or silent normalization. Run dev checks and the evidence command, checking its saved and rerun results. This issue implements the partition and its tests. The executable and final acceptance issues must run it with production artifacts.
