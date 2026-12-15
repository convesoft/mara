---
title: Purge redundant tests and repeated test workloads
status: in-progress
type: task
created_at: 2026-12-15T06:26:55Z
---

Remove duplicate and brittle tests while retaining distinct behavior and documented checks, including REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING and REQ-SAME-RESULT-ON-EVERY-HOST.

- [x] Audit duplicate coverage and remove low-signal tests.
- [x] Compare test work and verify the remaining suite and enforcement map.

The uncached six-project test run took 43.6 s after the purge and 91 s before it. The active top-level test count fell from 1,001 to 938. `pnpm run checks` passed, including 32 release tests. The enforcement map has no missing or unavailable checks.

## Decisions made

- Keep distinct failure modes and remove repeated executions even when this leaves more than half of the named tests.
- Check exact cold work for each operation at 1× and in the nightly 64× run. Keep the 1×, 4× and 16× release scaling checks.
- Share the direct CLI result across hosts and compare each host's response and files independently.

## CI timing

Target a tenfold reduction in elapsed CI time on both Linux jobs. Keep the checks required by ADR-CI-CHECKS and ADR-COUNTERS-GATE-PULL-REQUESTS.

- [ ] Profile CI and reduce the longest steps.
- [ ] Check the full workload and record how far the change gets.
