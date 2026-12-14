---
title: Investigate the ARM scaling failure for a vocabulary of nine-letter words
status: in-progress
type: bug
related:
  - mara-0xx0r9
  - mara-98y7dd
discovered_from: mara-v5279e
created_at: 2026-12-14T14:18:25Z
---

PR #114 ARM CI failed scaling::growth_per_doubling on d08b7f5. See https://github.com/convesoft/mara/actions/runs/49304096572/job/151703804040 and crates/mara/tests/performance/scaling.rs. The cold search for every 9-letter word measured 2.31× per doubling from 4× to 16×. Median CPU times at 1×, 4× and 16× were 4.035408, 11.559352 and 61.836912 ms with 5, 60 and 60 runs. The native search and performance code also ran successfully on ARM in PRs #112 and #113. The older mara-98y7dd predates the current measurement method.

- [ ] Reproduce the exact workload on ARM in isolation. Record the spread over multiple release runs and determine whether avoidable work in search or the vocabulary index puts this case over the limit. Keep REQ-NEAR-LINEAR-SCALING and ADR-SCALING-CPU-TIME intact, including the cold CLI, corpus, sample rule and 2.3× limit.
- [ ] If an avoidable cost is confirmed, reduce it and compare base and head for all vocabulary cases, work counts, typo matches and ranking under REQ-TYPO-TOLERANT-SEARCH and REQ-SEARCH-RANKING. If the evidence only supports a transient failure, document the measurements and conclusion in the tracker without speculative code changes.
