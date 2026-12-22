---
title: Explore how lean projects could assess runtime evidence
status: draft
type: task
priority: deferred
tags:
  - deferred
discovered_from: mara-2nm3z4
created_at: 2026-12-22T15:13:56Z
---

Decide whether lean projects need a gate over supplied run results. The static views in docs/project.mara.md select checks under REQ-LEAN-CHANGE-IMPACT and expose marker gaps under REQ-LEAN-VERIFICATION-GAPS. A read-only check once passed for a claim that also required safe deletion.

- [ ] Define how results would identify the candidate, contract revision and check revision without adding Verification or Evidence document types.
- [ ] Test how a proposed design would handle missing or conflicting results, stale revisions and partial coverage of a claim.
- [ ] Record whether to pursue a gate. Keep execution and runtime outcomes separate from static marker queries.
