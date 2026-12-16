---
title: Accept the manual performance run for the 0.4.0 release checklist
status: in-progress
type: task
parent: mara-qzp1gd
related:
  - mara-4dr2p2
  - mara-jgtxk5
created_at: 2026-12-16T13:32:48Z
---

The maintainer asked, “can we just accept the manual run and unblock the release?” The earlier decision in mara-jgtxk5 covered package verification only. Extend it to the hosted performance prerequisite for mara-chjvk9 under ADR-COUNTERS-GATE-PULL-REQUESTS, REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE. ADR-DISPATCHED-RELEASE still governs publication.

- [ ] Verify both jobs and compare the measured code and test selection with the 0.4.0 workspace.
- [ ] Replace only the scheduled-run dependency in mara-chjvk9 and preserve all four unchecked release steps.
