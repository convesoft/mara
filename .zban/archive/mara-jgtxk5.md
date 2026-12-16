---
title: Verify the manual performance run for package verification
status: done
type: task
priority: high
parent: mara-qzp1gd
related:
  - mara-4dr2p2
created_at: 2026-12-16T08:51:22Z
closed_at: 2026-12-16T08:55:30Z
---

Check the hosted performance prerequisite for mara-a4m588 under ADR-COUNTERS-GATE-PULL-REQUESTS, REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE.

- [x] Match the CPU growth and ignored 64× work-count tests on Linux x64 and arm64 against the expected selection for the manual Nightly performance run on main.
- [x] Replace only the performance blocker on mara-a4m588 and confirm that zban lists it as ready. Leave scheduled verification with mara-4dr2p2.

## Summary of changes

[Attempt 1 of Nightly performance](https://github.com/convesoft/mara/actions/runs/49755803987) passed on 2026-12-16. GitHub ran it via `workflow_dispatch` on `main` at [`b1fa2491998faa5c508b6cb58a68d3365449181a`](https://github.com/convesoft/mara/commit/b1fa2491998faa5c508b6cb58a68d3365449181a).

| Ubuntu 22.04 job | CPU growth | Ignored 64× work counts |
| --- | --- | --- |
| [x64](https://github.com/convesoft/mara/actions/runs/49755803987/job/153278200656) | 15/15 passed | 3/3 passed |
| [arm64](https://github.com/convesoft/mara/actions/runs/49755803987/job/153278200149) | 15/15 passed | 3/3 passed |

Each job's passing test names matched the expected selection exactly. The 64× tests were `cold_counts_64x`, `hub_counts_64x` and `snapshot_counts_64x`.

## Decisions made

- The maintainer decided, “Yes. Accept the manual pass for package verification and track automatic scheduling separately.” This run satisfies only the performance prerequisite for mara-a4m588. Verification of the first successful scheduled run remains open in mara-4dr2p2 and still blocks mara-chjvk9.
