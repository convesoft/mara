---
title: Record and verify the Linux reference machine for performance measurements
status: done
type: task
related:
  - mara-4dr2p2
created_at: 2026-12-14T20:11:16Z
closed_at: 2026-12-14T20:20:12Z
---

Document the reference setup for REQ-TIME-BUDGETS in `docs/performance.mara.md`. Check placement with the existing REQ-WORK-FOLLOWS-CHANGE counters and REQ-NEAR-LINEAR-SCALING tests. Absolute timings and nightly runs remain in mara-4dr2p2.

- [x] Verify the CPU model, cache group, SMT siblings and process affinity on omahawk.
- [x] Document how to reproduce the placement and lift the deferral on mara-4dr2p2.
- [x] Run both ignored 64× counters and the uncached release suite exclusively on CPUs 0-7. Record the results.

## Decisions made

- ADR-REFERENCE-MACHINE fixes reference runs to CPUs 0-7 on `omahawk`. Use the Linux core and cache IDs to check placement before each run. Keep contributor and CI defaults unchanged.

## Verification

- `hostname`, `uname -s` and `lscpu` identified `omahawk`, Linux and an AMD Ryzen 9 9950X3D. The shell allowed CPUs 0-31. CPUs 0-7 mapped to cores 0-7 and paired with 16-23. Linux reported `98304K` of shared L3 for `0-7,16-23`.

- `berth --exclusive taskset -c 0-7 cargo test --release --package mara --test performance -- --ignored` passed both `cold_counts_64x` and `snapshot_counts_64x`. `taskset -apc` showed `0-7` for all three threads of the test process.

- `NX_DAEMON=false NX_USE_LOCAL=true berth --exclusive taskset -c 0-7 pnpm run checks` passed. The uncached release suite passed 33 tests and skipped the two counters run separately. Every thread sampled with `taskset -apc` in the daemon, warm daemon and general scaling tests reported `0-7`.
- `pnpm run checks:fast` passed after installing Playwright Chromium 1248 in scratch. Mara found nothing to fix. Schema and project validation reported zero errors and warnings. The enforcement map and links show behavioral checks for both accepted performance requirements. `zban check` passed.

## Summary of Changes

Recorded the host and verification steps in `docs/performance.mara.md#verify-the-reference-machine`. Removed the deferral on mara-4dr2p2. Work counts and scaling ratios do not establish absolute time budgets. The budget measurements and nightly runs remain open there.
