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
  - mara-dme363
  - mara-7j7vjx
  - mara-3w54es
  - mara-w8fjf7
  - mara-2s2kr4
created_at: 2026-12-28T16:35:09Z
---

Confirm the real executable passes every applicable suite and all internal contract replacements. Bring each post-pin Rust change into the candidate and classify any wording difference in a separate Mara decision. Do not count unverified audit scope or waive unresolved behavior.

Mara items: ADR-PORT-CHECKS, ADR-PORT-BASELINE, ADR-PORT-PARITY, ADR-PORT-PROOF, ADR-PORT-EVIDENCE, REQ-NEAR-LINEAR-SCALING, REQ-TIME-BUDGETS.

Check in disposable projects. Run all executable suites, compare both Rust baselines, dev verify cli and dev verify writes with an implementation trace, native sandbox reports and dev benchmark cli. Collect profile and source provenance, counters, scaling and $interrogate results. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Retain ADR-PORT-REFERENCE-DEFECTS checks of the final multibyte character for deletion and move. Preserve the Rust reproductions and require safe Blood edits.

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Keep legacy project detection, refusal without changes and accurate guidance to the Rust command. Do not expose a Blood conversion command, tool or API, or call Rust from Blood. Run the shared assertions and record conversion evidence separately under mara-7j7vjx.

Retain the download controls in mara-dme363. Finish independent client work in mara-19zxmv, then require the settled outcomes before accepting the executable.

Run mara-7j7vjx against the actual Blood executable. Check each shared part of CLI and MCP parity, prime, guide, selection, nested validation, init, no-network tests and the daemon browser listener. Exercise lookup of the absent command with no writes, and read a project produced by the Rust converter. Check all 322 raw cases and the dedicated Rust conversion results. The addon and browser module follow this gate.
