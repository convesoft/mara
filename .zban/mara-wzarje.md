---
title: Record and verify the Linux reference machine for performance measurements
status: in-progress
type: task
related:
  - mara-4dr2p2
created_at: 2026-12-14T20:11:16Z
---

Document the reference setup for REQ-TIME-BUDGETS in `docs/performance.mara.md`. Check placement with the existing REQ-WORK-FOLLOWS-CHANGE counters and REQ-NEAR-LINEAR-SCALING tests. Absolute timings and nightly runs remain in mara-4dr2p2.

- [ ] Verify the CPU model, cache group, SMT siblings and process affinity on omahawk.
- [ ] Document how to reproduce the placement and lift the deferral on mara-4dr2p2.
- [ ] Run both ignored 64× counters and the uncached release suite exclusively on CPUs 0-7. Record the results.
