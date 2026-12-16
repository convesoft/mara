---
title: Allow manual Nightly performance runs on main
status: in-progress
type: task
priority: high
parent: mara-qzp1gd
related:
  - mara-4dr2p2
created_at: 2026-12-16T08:28:26Z
---

The first scheduled night produced no run. Let maintainers start the hosted checks for REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE on main under ADR-COUNTERS-GATE-PULL-REQUESTS and ADR-CI-CHECKS. Verification of the first successful scheduled run stays in mara-4dr2p2.

- [ ] Enable manual starts on main and document the command.
- [ ] Verify workflow syntax and confirm that the schedule, job steps, permissions, matrix and baseline lookup stay unchanged.
