---
title: Accept the manual performance run for the 0.4.0 release checklist
status: done
type: task
parent: mara-qzp1gd
related:
  - mara-4dr2p2
  - mara-jgtxk5
created_at: 2026-12-16T13:32:48Z
closed_at: 2026-12-16T13:34:19Z
---

The maintainer asked, “can we just accept the manual run and unblock the release?” The earlier decision in mara-jgtxk5 covered package verification only. Extend it to the hosted performance prerequisite for mara-chjvk9 under ADR-COUNTERS-GATE-PULL-REQUESTS, REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE. ADR-DISPATCHED-RELEASE still governs publication.

- [x] Verify both jobs and compare the measured code and test selection with the 0.4.0 workspace.
- [x] Replace only the scheduled-run dependency in mara-chjvk9 and preserve all four unchecked release steps.

## Summary of changes

[Manual Nightly performance run 49755803987](https://github.com/convesoft/mara/actions/runs/49755803987) passed on 2026-12-16 via `workflow_dispatch` on `main` at [`b1fa2491998faa5c508b6cb58a68d3365449181a`](https://github.com/convesoft/mara/commit/b1fa2491998faa5c508b6cb58a68d3365449181a). Both triggers use the same job matrix and nextest filters. Each job’s passing test names matched the expected selection exactly.

| Ubuntu 22.04 job | CPU growth | Ignored 64× work counts |
| --- | --- | --- |
| [x64](https://github.com/convesoft/mara/actions/runs/49755803987/job/153278200656) | 15/15 passed | 3/3 passed |
| [arm64](https://github.com/convesoft/mara/actions/runs/49755803987/job/153278200149) | 15/15 passed | 3/3 passed |

[Changes through the release checklist base](https://github.com/convesoft/mara/compare/b1fa2491998faa5c508b6cb58a68d3365449181a...5e29223652ebbddbaadc22f512ca9b7542688c40) advanced the workspace version from `0.4.0-rc.2` to `0.4.0`. The measured Rust code, tests, workflow and nextest filters stayed unchanged.

## Decisions made

- Accept this pass for the 0.4.0 hosted performance prerequisite. In mara-chjvk9 this task replaces mara-4dr2p2 in place, preserving the other 42 dependencies in order. Verification of automatic scheduling remains open in mara-4dr2p2.
- Leave the maintainer’s four release steps unchecked. This decision authorizes neither publication nor tagging.
