---
title: Prove which Blood artifacts and tests ran
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
created_at: 2026-12-28T16:33:01Z
---

Bind each fresh report to the exact clean source tree, evaluated Blood source, compiler, dependencies, target, profile and artifact bytes. Check test and release executables separately. Keep the existing dev evidence Rust workflow intact. Check a current candidate against the Rust-only contract list.

Mara items: ADR-PORT-EVIDENCE, ADR-TEST-EVIDENCE, ADR-PORT-PROOF, ADR-PORT-HOOKS, REQ-LEAN-TEST-GATE, REQ-LEAN-TEST-EXECUTION.

Check in disposable projects. Reproduce and reject a stale passing run relabeled with the newer failing SHA, absent paths, a wrong profile, unindexed test cases, refused cases, and missing reports. Run a positive and negative full proof through the installed results reader. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-REPORTS. The runner must fail if it would treat a stale report as current. A package test can run without reading any MARA_* variable. Stage and compare the actual artifacts for those tests separately.
