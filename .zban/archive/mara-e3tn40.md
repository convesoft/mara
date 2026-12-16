---
title: Allow manual Nightly performance runs on main
status: done
type: task
priority: high
parent: mara-qzp1gd
related:
  - mara-4dr2p2
created_at: 2026-12-16T08:28:26Z
closed_at: 2026-12-16T08:36:13Z
---

The first scheduled night produced no run. Let maintainers start the hosted checks for REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE on main under ADR-COUNTERS-GATE-PULL-REQUESTS and ADR-CI-CHECKS. Verification of the first successful scheduled run stays in mara-4dr2p2.

- [x] Enable manual starts on main and document the command.
- [x] Verify workflow syntax and confirm that the schedule, job steps, permissions, matrix and baseline lookup stay unchanged.

## Summary of Changes

Added an input-free manual trigger to Nightly performance and documented the command in the CI guidance. Actionlint passed. A parsed YAML comparison against origin/main found only the new trigger and branch guard. Mara validation, zban check, fast checks and the exclusive full suite passed. No hosted run was started.

## Decisions made

- Reuse the scheduled job on `main` so both triggers run the same checks. Skip other refs to keep the measurements on the same branch.
- Keep the comparison baseline on successful scheduled runs. A manual run cannot establish that the schedule works.
