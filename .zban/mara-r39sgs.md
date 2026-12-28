---
title: Prove the three Blood surfaces together on one commit
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xcsa90
created_at: 2026-12-28T16:35:09Z
---

Record the exact accepted build set, current upstream deltas, per-contract results, benchmark comparisons and all verified review outcomes at one immutable SHA. Prepare the decision to switch or roll back. Leave the installed Rust Mara and source unchanged.

Mara items: ADR-PORT-BASELINE, ADR-PORT-CHECKS, ADR-PORT-HOSTS, ADR-PORT-SANDBOX, ADR-PORT-EVIDENCE, ADR-PORT-PROOF, ADR-PORT-PARITY, ADR-WRITE-MODEL, ADR-BENCHMARK-CLI.

Check in disposable projects. Require all suites with MARA_BIN, MARA_NODE_ADDON and MARA_BROWSER_MODULE, both CLI profiles, dev verify cli and writes, actual writer order, native sandbox checks, Rust and Blood benchmarks for cli, addon and browser, explained regressions and a final $interrogate with no open verified findings. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
