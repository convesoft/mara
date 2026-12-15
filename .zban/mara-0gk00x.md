---
title: Purge redundant tests and repeated test workloads
status: in-progress
type: task
created_at: 2026-12-15T06:26:55Z
---

Remove duplicate and brittle tests while retaining distinct behavior and documented checks, including REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING and REQ-SAME-RESULT-ON-EVERY-HOST.

- [ ] Audit duplicate coverage and remove low-signal tests.
- [ ] Compare test work and verify the remaining suite and enforcement map.
