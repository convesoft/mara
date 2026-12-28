---
title: Reproduce lean views and gates on the real program set
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-e3swe7
  - mara-7cjrze
  - mara-0ysf4j
  - mara-5k4t86
created_at: 2026-12-28T16:34:12Z
---

Run all shipped templates against the new engine, including verification and decision changes, risks, test executions, ambiguity, test declarations, gates and scan compatibility. Share shipped rule sources and defaults.

Mara items: REQ-TEMPLATE-ACCEPTANCE-RULES, REQ-TEMPLATE-GATES-PROVE-READINESS, REQ-LEAN-GROUNDING, REQ-LEAN-ENFORCEMENT, REQ-LEAN-TEST-GATE, REQ-LEAN-TEST-CHANGES, REQ-LEAN-VERIFICATION-CHANGES.

Check in disposable projects. Compare all template suite rows, diagnostics, failures and statuses with both Rust revisions. Verify intentional scan changes explicitly and check the new ambiguous-location cases. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
