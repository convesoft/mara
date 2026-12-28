---
title: Prove the complete Blood executable against Rust
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-hh60gq
  - mara-35a75w
  - mara-1gwhd8
  - mara-ry0jzx
  - mara-9014t6
  - mara-dme363
created_at: 2026-12-28T16:35:09Z
---

Confirm the real executable passes every applicable suite and all internal contract replacements. Bring each post-pin Rust change into the candidate and classify any wording difference in a separate Mara decision. Do not count unverified audit scope or waive unresolved behavior.

Mara items: ADR-PORT-CHECKS, ADR-PORT-BASELINE, ADR-PORT-PARITY, ADR-PORT-PROOF, ADR-PORT-EVIDENCE, REQ-NEAR-LINEAR-SCALING, REQ-TIME-BUDGETS.

Check in disposable projects. Run all executable suites, compare both Rust baselines, dev verify cli and dev verify writes with an implementation trace, native sandbox reports and dev benchmark cli. Collect profile and source provenance, counters, scaling and $interrogate results. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Keep the reproductions for ADR-PORT-REFERENCE-DEFECTS. The reference remains unchanged. Show the separate Blood regressions that satisfy the original deletion and conversion contracts.

Keep ordinary conversion work independent. Final executable proof must also cover the indistinguishable interrupted projects and the maintainer’s decision on preserving pending assertions in mara-9014t6.

Retain the download controls in mara-dme363. Finish independent client work in mara-19zxmv, then require the settled outcomes before accepting the executable.
