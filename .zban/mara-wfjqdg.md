---
title: Make 20 checks of the code suite fail when the behavior they name breaks
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T22:27:43Z
---

Outcome: 20 checks of the `code` suite of `crates/mara/tests` that could not fail, or failed for too little, fail when the behavior they name breaks.

Unit `strengthen:mara-tests/code` of the slop audit. Findings: mara-tests-03/f4, f6, f8, f9; mara-tests-05/f2, f3; mara-tests-06/f1, f2; mara-tests-07/f1, f2, f7, f8; mara-tests-08/f9, f10; mara-tests-09/f3, f4, f5, f6, f8, f9.

Test code only. No Mara item changes, and every `@mara` marker stays on its test. The tests verify REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, REQ-TEST-DECLARATIONS, REQ-WARN-OUTDATED-PIN, REQ-UPDATE-OUTDATED-PINS, REQ-EXPLAIN-OUTCOMES, REQ-TEMPLATE-GATES-PROVE-READINESS and ADR-GRAMMAR-WATCHDOG-THREAD, among others.

- [ ] Strengthen each finding that the code still confirms
- [ ] For each, a break of the product passes the old test and fails the new one
- [ ] Each changed test passes ten times in a row
