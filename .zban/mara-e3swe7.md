---
title: Execute bounded rules, queries and explanations
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-fxg6gk
  - mara-ns9k68
created_at: 2026-12-28T16:34:12Z
---

Integrate real confined Soufflé, stream and validate outputs, handle provenance, diagnostic rows, gate and report outcomes, explanations and cancellation. Keep all limits including escaped proof sizes and deadlines.

Mara items: REQ-EVALUATION-TIME-LIMIT, REQ-EXPLAIN-OUTCOMES, REQ-PROGRAM-FAULTS-REPORTED, REQ-UNAVAILABLE-NOT-PARTIAL, ADR-MARA-COMPUTES-GATE-OUTCOME, ADR-SOUFFLE-ROOT-PROOFS.

Check in disposable projects. Run programs, explain, fixtures, gate and fault cases. Split streams at every boundary, reject invalid replies and exercise missing stderr, timeouts, truncation, cancellation and repeated work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Keep the original probe inputs, including malformed JSON rows, at the direct evaluator boundary in Blood. In review4, short-row and extra-row return recorded rows and not-row gives the recorded fault. The three invalid CLI inputs must still be refused before evaluation. Run all five admitted trial programs at the same direct boundary with the original snapshot relations. Keep the two existing Rust tests.
