---
title: Investigate the ARM scaling failure for repeated Status rows
status: in-progress
type: bug
discovered_from: mara-z7f0e4
created_at: 2026-12-14T14:49:56Z
---

On a Linux Apple M1 at 9df9687, the release test `scaling::per_row_growth_per_doubling` failed in `berth --exclusive pnpm run checks` with `NX_DAEMON=false NX_USE_LOCAL=true`. The branch changed only zban records. Validation of RepeatedStatus grew 2.33× per doubling from 4× to 16×. The median CPU times at 1×, 4× and 16× were 4.707419, 6.386375 and 34.759291 ms, with 60 samples at each size. The host has two CPU classes. The failing run allowed both.

- [ ] Determine whether the failure reproduces on ARM and whether validation does avoidable work on repeated Status rows. Preserve REQ-NEAR-LINEAR-SCALING and ADR-SCALING-CPU-TIME.

One full run on the four performance cores with `berth --exclusive taskset -c 4-7 pnpm run checks` passed all 33 release tests on unchanged code. That run does not establish whether core placement caused the failure.
