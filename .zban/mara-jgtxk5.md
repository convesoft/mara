---
title: Verify the manual performance run for package verification
status: in-progress
type: task
priority: high
parent: mara-qzp1gd
related:
  - mara-4dr2p2
created_at: 2026-12-16T08:51:22Z
---

Check the hosted performance prerequisite for mara-a4m588 under ADR-COUNTERS-GATE-PULL-REQUESTS, REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE.

- [ ] Match the CPU growth and ignored 64× work-count tests on Linux x64 and arm64 against the expected selection for the manual Nightly performance run on main.
- [ ] Replace only the performance blocker on mara-a4m588 and confirm that zban lists it as ready. Leave scheduled verification with mara-4dr2p2.
