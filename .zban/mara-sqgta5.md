---
title: Verify macOS resource limits, file watching and daemon performance
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-txbf8x
  - mara-9mq6t5
discovered_from: mara-bx82k0
created_at: 2026-11-16T17:12:33Z
---

`docs/rules/evaluation.mara.md#evaluation-limits-and-errors` bounds a native evaluation with `RLIMIT_AS` (1 GiB) and `RLIMIT_FSIZE` (64 MiB) set on the `souffle` child in `mara::rules`. Both were tested on Linux only. macOS may not enforce `RLIMIT_AS`, and the Soufflé build for macOS arm64 was never tried (docs/distribution.mara.md, Open questions). The time limit holds on every host.

- [ ] Run the memory- and output-limit cases of the program fault tests in `crates/mara/tests/programs/faults.rs` on macOS arm64; if `RLIMIT_AS` is not enforced, choose another mechanism and record it in `docs/rules/evaluation.mara.md#evaluation-limits-and-errors`

Coordinate the macOS runner with mara-ag4ees. This issue stays deferred. It does not change the release prerequisites.

## mara-txbf8x

Exercise native file watching on macOS, with a full rescan on dropped events and the same freshness tests as Linux.

- [ ] Watch the sessions' directories with FSEvents or kqueue, debounced as on Linux, with a full rescan on a dropped event
- [ ] Test it as `crates/mara/tests/daemon/fresh.rs` does, once a macOS run exists (coordinate with mara-ag4ees)

## mara-9mq6t5

Verify concurrency cases and daemon CPU scaling on macOS alongside the platform resource-limit probes.

- [ ] Measure daemon CPU time on macOS, evaluating `proc_pid_rusage` as a replacement for Linux `/proc`, and document the method in `docs/performance.mara.md#measure-work-and-scaling`.
- [ ] The concurrency cases and the daemon scaling cases compile and pass on macOS

See REQ-PROGRAM-FAULTS-REPORTED, ADR-KEEP-PLATFORMS-AND-NODE, ADR-ON-DEMAND-DAEMON, REQ-NEVER-STALE, REQ-READS-DURING-VALIDATION, REQ-NEAR-LINEAR-SCALING, ADR-SCALING-CPU-TIME.
