---
title: Match scan identity and comparisons across revisions
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-ztr2b2
  - mara-k9aje2
created_at: 2026-12-28T16:34:12Z
---

Compute the same complete scan descriptor, hash, version and change rows from the supplied inputs, including program contents, settings and grammar pins. Keep the existing public formats.

Mara items: REQ-SCAN-HASH, REQ-SCAN-CHANGES, ADR-SCAN-INPUTS, ADR-SCANNER-VERSION, REQ-LEAN-COMPARISON-UNAVAILABLE, REQ-LEAN-VERIFICATION-SNAPSHOT.

Check in disposable projects. Run every one-setting and ordering perturbation, explicit defaults and comments, old/new snapshot comparisons, unavailable causes, test and verification changes. Compare all values with Rust. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
