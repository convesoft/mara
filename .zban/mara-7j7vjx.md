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

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Keep each original test, assertion, reference case and the complete 415-entry inventory. The 22 identities owned by mara-ayc6xg require Rust results. The other 393 require Blood results. Keep accurate labels, source identities and independent checks of the reports for both. Never count Rust results as Blood passes.

Mara items: ADR-PORT-CONVERSION, ADR-PORT-CHECKS, ADR-PORT-PARITY, ADR-PORT-REPORTS, ADR-PORT-PROOF, ADR-PORT-HOSTS, REQ-CONVERT-DIRECTIVE-CORPUS, REQ-CLI-MCP-PARITY, REQ-REFUSED-EDIT-CHANGES-NOTHING.

- [ ] Implement separate accounting for the complete unchanged Rust suites, including the ten unit, 28 integration and one performance tests for conversion. Make the evidence command require Blood for every shared assertion. Prove missing, relabelled, duplicate and failed evidence fails closed.
- [ ] Retain all 322 raw CLI comparisons. Check the initial legacy validation in the convert case. Identify precisely the absent command, its tool, listings, host exports and guidance in each affected comparison. Fail on any extra change to status, file state, item, link, byte or unrelated text.
- [ ] Test these rules on disposable fixtures, real reports and the available builds. Require a missing production surface to remain unproven. Include controls showing that losing another tool, refusal, link or suite fails the gate.

Implement the checks here. Run them on the finished executable in mara-mghpgq, the Node addon in mara-e4t4aa, the browser module in mara-xcsa90 and all three together in mara-r39sgs. Do not wait for those builds to implement the checks. No wrapper for invoking Rust from Blood, wholesale filtering of mixed cases, change to original expectations or silent normalization. Run dev checks and exercise the evidence command, checking saved and rerun results.
