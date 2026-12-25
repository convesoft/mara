---
title: Decide whether pull requests run x64 on Blacksmith and stop waiting for arm64
status: done
type: task
tags:
  - maintainer
discovered_from: mara-xfx1cp
created_at: 2026-12-25T15:36:53Z
closed_at: 2026-12-25T15:50:07Z
---

## Goal

Cut the wall time of CI at least 2x. The changes to the workflow reach 1.5x on GitHub's free runners. This issue decides the two things that would bring a pull request's full run to about 100 s, which is 2.9x. One of the two trial runs reached that.

## Context

Trial on pull request #321, with three Native jobs, the early builds and the toolchain cache, and warm caches. Seconds per job. GitHub's column holds medians of five reruns of run 51796333938. Blacksmith's columns hold both warm runs of each size (runs 51801339367 and 51804969242).

| Job | GitHub free, 4 vCPU | Blacksmith 4 vCPU | Blacksmith 8 vCPU |
| --- | --- | --- | --- |
| Hosts x64 | 179 | 84, 82 | 62, 59 |
| Native x64, three jobs | 117 to 144 | 59 to 76, one of 160 | 59 to 71 |
| Release x64 | 107 | 65, 61 | 53, 49 |
| Hosts arm64 | 153 | 196, 196 | 142, 149 |
| Native arm64, three jobs | 103 to 118 | 121 to 144 | 102 to 127 |
| Release arm64 | 94 | 106, 108 | 83, 80 |
| Wall time of the run | 196 | 214, 219 | 162, 167 |

- Blacksmith's x64 runners finish these jobs in about half the time. Its arm64 runners are slower than GitHub's free ones at 4 vCPUs and equal at 8.
- With x64 on Blacksmith at 4 vCPUs and arm64 on GitHub (run 51807627756, one run), the wall time is 179 s. Hosts on arm64 sets it at 164 s, and the x64 jobs take 58 to 83 s.
- So faster x64 runners alone gain 8%. They pay only when a pull request does not wait for arm64.
- Of the 654 CI runs of the 30 days to 2026-12-25, 15 failed. One failed on arm64 alone, a push to `main` in `mara::performance code_add::no_other_operation_connects_to_another_machine`, a test that failed on x64 alone on another day.
- Prices read on 2026-12-25: Blacksmith x64 at 4 vCPUs costs $0.008 a minute, with 3,000 free minutes a month. The five x64 jobs of a full run take about 6 minutes together, so the 370 full runs of 30 days take about 2,200 minutes, $18 at the list price before the free minutes (inferred).
- Depot costs $0.012 a minute at that size and was not tried, because its GitHub app is not installed on the organization.
- The jobs of the CI workflow get a read-only token and no secret. A third party's runners would see the code of pull requests, which is public. The release workflow would stay on GitHub's runners.

## Question for the maintainer

1. May the x64 jobs of the CI workflow run on Blacksmith's 4 vCPU runners?
2. May the required checks of a pull request be the x64 checks alone, with arm64 still run on every pull request and required on `main`?

Recommendation: both or neither. In the two warm runs at 4 vCPUs, the x64 required check finished 100 s and 181 s after the request. The second run had one Native job of 160 s, of which the checkout took 90 s. So together a pull request's full run would take about 100 s when no step stalls, and two runs do not show how often one does. An arm64 failure would then show on the pull request without blocking it, and on `main` after the merge, where AGENTS.md already tells the author to fix or revert it.

The 8 vCPU runners cost twice as much and shorten the slowest x64 job from 84 s to 62 s.

Changing the required checks changes the ruleset of `main` and ADR-CI-CHECKS, the Mara item of this issue.

## Tasks

- [x] Maintainer decides

## Decision

The maintainer decided on 2026-12-25 to stay on GitHub's free runners. The x64 jobs do not move to Blacksmith, and the required checks of a pull request stay as they are. Nothing changes in the workflow, the ruleset or ADR-CI-CHECKS.

The measurements above stay as the record of the trial, for when the question returns.
