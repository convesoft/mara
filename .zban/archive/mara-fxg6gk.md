---
title: Launch only confined Soufflé from Blood
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:34:11Z
closed_at: 2026-12-29T10:36:44Z
---

Port mandatory Landlock and seccomp, executable and loader handling, descriptor and process lifetime, signals, resource budgets and pre-exec failures. Prepare all memory and policy before fork. Use a minimal reviewed native boundary for required system calls.

Mara items: ADR-PORT-SANDBOX, ADR-SOUFFLE-SANDBOX, ADR-SANDBOX-REQUIRED, ADR-SOUFFLE-AS-PROCESS, REQ-PROGRAMS-ONLY-COMPUTE, REQ-EVALUATION-TIME-LIMIT.

Check in disposable projects. Start actual Mara and Soufflé on Linux x64 and arm64. Repeat the existing confinement suite, setup refusals and unavailable-Landlock case. Verify no unconfined run or output on failure. Keep the existing defensive checks and limits. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Progress

- [x] The workflow `Blood launcher` passes on native x64 and arm64 kernels.

Compared `launch.c` and `policy.blood` with `rules.rs` and `rules/sandbox.rs` line by line. The Landlock rights by ABI, seccomp tables, limits, descriptors, environment, umask, signals and refusals agree. All 35 system call numbers equal those of the Linux headers for x64 and arm64.

One difference is fixed: a child whose parent had ended left without a report, which the launcher took for a started Soufflé. It now reports `ESRCH`, as Rust does.

Proof on x64, in disposable copies: `dev blood test` 61 of 61 cold, and 37 cached and 24 run again warm. `dev blood check` exits 0. `dev verify blood` passes 100 of 100. `dev checks` passes 1,110 nextest and 220 Vitest cases. Each of 15 source changes that drop one restriction fails the tests of the sandbox.

Ruled out: public functions before the evaluation calls them, because `blood lint` refuses those, and private methods, because another file cannot call them. They are private functions of `mara.sandbox`.

## Summary of Changes

Add `blood/mara/sandbox/`, which starts Soufflé only inside Landlock and seccomp and refuses when either cannot be applied.

The workflow `Blood launcher` passed on native x64 and arm64 kernels at a4840684 (run 52390719819). After the merge with the new executable entry, `dev blood test` passes 120 of 120 and `dev verify blood` 137 of 137 on x64. mara-e3swe7 connects the launcher to evaluation.
