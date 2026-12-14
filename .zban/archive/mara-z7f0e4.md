---
title: Investigate the ARM scaling failure for a vocabulary of nine-letter words
status: done
type: bug
related:
  - mara-0xx0r9
  - mara-98y7dd
discovered_from: mara-v5279e
created_at: 2026-12-14T14:18:25Z
closed_at: 2026-12-14T14:52:37Z
---

PR #114 ARM CI failed scaling::growth_per_doubling on d08b7f5. See https://github.com/convesoft/mara/actions/runs/49304096572/job/151703804040 and crates/mara/tests/performance/scaling.rs. The cold search for every 9-letter word measured 2.31× per doubling from 4× to 16×. Median CPU times at 1×, 4× and 16× were 4.035408, 11.559352 and 61.836912 ms with 5, 60 and 60 runs. The native search and performance code also ran successfully on ARM in PRs #112 and #113. The older mara-98y7dd predates the current measurement method.

- [x] Reproduce the exact workload on ARM in isolation. Record the spread over multiple release runs and determine whether avoidable work in search or the vocabulary index puts this case over the limit. Keep REQ-NEAR-LINEAR-SCALING and ADR-SCALING-CPU-TIME intact, including the cold CLI, corpus, sample rule and 2.3× limit.
- [x] If an avoidable cost is confirmed, reduce it and compare base and head for all vocabulary cases, work counts, typo matches and ranking under REQ-TYPO-TOLERANT-SEARCH and REQ-SEARCH-RANKING. If the evidence only supports a transient failure, document the measurements and conclusion in the tracker without speculative code changes.

## Summary of Changes

The nine-letter search grew by a median 1.987× per doubling from 4× to 16×, with a range of 1.983× to 1.989×. All five runs passed at the first look. The [ARM rerun](https://github.com/convesoft/mara/actions/runs/49304096572/job/151714298260) passed on unchanged d08b7f5. The evidence supports a transient failure. The original runner's cause remains unknown.

### ARM measurements

I fixed the run count at five before testing on an eight-core Apple M1 with Linux aarch64 and Rust 1.100.0. The search and performance sources at 9df9687 match d08b7f5. Under `berth --exclusive`, I isolated the `VOCABULARIES` loop in a temporary release test and printed medians after sampling. Each case used the original generator, cold CLI, CPU timer, warm-up, sample rule and assertion. All 30 cases passed. I removed the temporary test before running the repository checks.

Each time is the median CPU time in milliseconds. Samples follow size order. Growth is `sqrt(median_16x / median_4x)`.

| Letters | Run | 1× | 4× | 16× | Samples | Growth per doubling |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| 7 | 1 | 1.186668 | 3.041665 | 11.187832 | 5, 5, 5 | 1.9179× |
| 7 | 2 | 3.315499 | 3.181250 | 11.192292 | 5, 60, 60 | 1.8757× |
| 7 | 3 | 3.304458 | 7.787500 | 28.471416 | 5, 5, 5 | 1.9121× |
| 7 | 4 | 3.354874 | 7.861833 | 28.621042 | 5, 5, 5 | 1.9080× |
| 7 | 5 | 3.297043 | 7.848709 | 28.652375 | 5, 5, 5 | 1.9107× |
| 9 | 1 | 2.171457 | 6.596625 | 25.962085 | 5, 5, 5 | 1.9839× |
| 9 | 2 | 2.247584 | 6.588290 | 25.999375 | 5, 5, 5 | 1.9865× |
| 9 | 3 | 2.116709 | 6.573834 | 26.000123 | 5, 5, 5 | 1.9887× |
| 9 | 4 | 2.164706 | 6.613417 | 26.007041 | 5, 5, 5 | 1.9830× |
| 9 | 5 | 2.121502 | 6.583291 | 26.017626 | 5, 5, 5 | 1.9880× |
| 19 | 1 | 0.685124 | 1.347749 | 4.252793 | 5, 5, 5 | 1.7764× |
| 19 | 2 | 0.691333 | 1.339293 | 4.257500 | 5, 5, 5 | 1.7830× |
| 19 | 3 | 0.700959 | 1.353415 | 4.240959 | 5, 5, 5 | 1.7702× |
| 19 | 4 | 0.660083 | 1.342209 | 4.218999 | 5, 5, 5 | 1.7729× |
| 19 | 5 | 2.114958 | 3.772084 | 11.322251 | 60, 60, 60 | 1.7325× |
| 32 | 1 | 0.607958 | 1.133543 | 3.327209 | 5, 5, 5 | 1.7133× |
| 32 | 2 | 0.614083 | 1.125042 | 3.325165 | 60, 60, 60 | 1.7192× |
| 32 | 3 | 1.944041 | 1.203041 | 3.390250 | 5, 60, 60 | 1.6787× |
| 32 | 4 | 0.602083 | 1.134377 | 3.310375 | 5, 5, 5 | 1.7083× |
| 32 | 5 | 0.619334 | 1.130957 | 3.348167 | 60, 60, 60 | 1.7206× |
| 200 | 1 | 0.504919 | 0.773290 | 1.905833 | 5, 5, 5 | 1.5699× |
| 200 | 2 | 0.495708 | 0.773875 | 1.900542 | 5, 5, 5 | 1.5671× |
| 200 | 3 | 1.649752 | 2.271832 | 4.864957 | 5, 5, 5 | 1.4634× |
| 200 | 4 | 0.499832 | 0.775293 | 1.900957 | 5, 5, 5 | 1.5659× |
| 200 | 5 | 0.500917 | 0.770667 | 1.911585 | 5, 5, 5 | 1.5749× |
| 3 to 30 | 1 | 1.692541 | 5.050291 | 19.563457 | 60, 60, 60 | 1.9682× |
| 3 to 30 | 2 | 1.710749 | 5.044957 | 19.550458 | 5, 5, 5 | 1.9686× |
| 3 to 30 | 3 | 1.680541 | 5.071666 | 19.549957 | 5, 5, 5 | 1.9633× |
| 3 to 30 | 4 | 1.699541 | 5.046042 | 19.514251 | 5, 5, 5 | 1.9665× |
| 3 to 30 | 5 | 1.714541 | 5.063251 | 19.592751 | 60, 60, 60 | 1.9671× |

### Search work

In separate checks, all 18 case and size combinations returned one narrative result for `docs/words.mara.md` with the expected excerpt from line 3, no diagnostics and no cursor. Each reported three reads, three hashes, one parse, one snapshot build and zero for every other work counter.

I sampled the program counter every 100 microseconds in 20 separate nine-letter searches per size. At 4×, `Spellings::candidates` and `Spellings::new` accounted for 587 and 172 of 1,267 samples. At 16×, they accounted for 2,459 and 772 of 5,381. Together they held about 60% at both sizes.

Each nine-letter word contributes 46 index entries for zero, one or two deletions. Replaying the seeded words and bucket hashes gave 92,000 entries at 4× and 368,000 at 16×. The query visits every indexed variant, so the sum of squared bucket sizes counts the entries inspected. That count grew 3.99× for four times the words, from 362,078 to 1,445,112. The largest bucket held 14 entries at both sizes.

## Decisions made

- Keep search and the scaling test unchanged. The profile and bucket counts show no excess growth that explains the CI failure.

## Verification

- `pnpm run checks:fast` passed, including the typo matching, ranking, excerpt and cold work tests.
- The worktree CLI found nothing to fix. Schema and project validation reported zero errors and warnings. The enforcement map and links show behavioral checks for all three requirements. ADR-SCALING-CPU-TIME requires no separate check.
- With `NX_DAEMON=false NX_USE_LOCAL=true`, `berth --exclusive pnpm run checks` passed `scaling::growth_per_doubling`. The separate RepeatedStatus failure in mara-50hcsh left one test unrun. The release suite reported 31 passes and one failure.
- To complete the suite on one CPU class, I ran `berth --exclusive taskset -c 4-7 pnpm run checks` once with the same environment. All 33 release tests passed. Both full runs bypassed the performance cache.
