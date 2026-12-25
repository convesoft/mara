---
title: Report an output write that the Soufflé sandbox stopped as a fault
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-ptq6xc
created_at: 2026-11-16T21:47:35Z
closed_at: 2026-12-25T12:36:18Z
---

Goal: an evaluation whose Soufflé tried to write outside the private directory, and was stopped by the sandbox, is a fault instead of a passing result.

Context: `docs/rules/evaluation.mara.md#linux-sandbox` denies every write outside `out/`. Soufflé 2.5 skips an output file it cannot open without a message and exits 0 (probe of 2026-11-16, see RISK-SOUFFLE-REACHES-OUTSIDE), so a planted `.output` to a path outside is stopped and the evaluation returns the program's rows. Only a program past the admission check can hold such a directive (`docs/rules/index.mara.md#admitted-program-profile` refuses every input and output directive). Landlock returns `EACCES` and has no mode that ends the process; seeing the denial needs kernel audit records, ptrace or seccomp user notification. Tested in `planted_directives_cannot_read_or_write_outside` (`crates/mara/src/rules/sandbox/tests.rs`).

- [ ] Decide whether a stopped write must fail the evaluation, and by which mechanism

If denial must fail evaluation, change the planted-write test to require that fault.

See ADR-SOUFFLE-SANDBOX, ADR-PROGRAM-PROFILE, REQ-PROGRAM-FAULTS-REPORTED.

## Reasons for Cancelling

The maintainer agreed on 2026-12-25. The sandbox already stops the write, and only a program past the admission check could attempt one. Reporting it would need kernel audit records, ptrace or seccomp user notification. `docs/rules/evaluation.mara.md#linux-sandbox` documents that such a write is stopped and the outcome holds the program's rows. That behavior is unchanged.
