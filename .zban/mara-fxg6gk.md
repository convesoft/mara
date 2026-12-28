---
title: Launch only confined Soufflé from Blood
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:34:11Z
---

Port mandatory Landlock and seccomp, executable and loader handling, descriptor and process lifetime, signals, resource budgets and pre-exec failures. Prepare all memory and policy before fork. Use a minimal reviewed native boundary for required system calls.

Mara items: ADR-PORT-SANDBOX, ADR-SOUFFLE-SANDBOX, ADR-SANDBOX-REQUIRED, ADR-SOUFFLE-AS-PROCESS, REQ-PROGRAMS-ONLY-COMPUTE, REQ-EVALUATION-TIME-LIMIT.

Check in disposable projects. Start actual Mara and Soufflé on Linux x64 and arm64. Repeat the existing confinement suite, setup refusals and unavailable-Landlock case. Verify no unconfined run or output on failure. Keep the existing defensive checks and limits. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
