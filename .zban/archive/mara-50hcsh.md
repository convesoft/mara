---
title: Investigate the ARM scaling failure for repeated Status rows
status: done
type: bug
discovered_from: mara-z7f0e4
created_at: 2026-12-14T14:49:56Z
closed_at: 2026-12-14T15:43:38Z
---

On a Linux Apple M1 at 9df9687, the release test `scaling::per_row_growth_per_doubling` failed in `berth --exclusive pnpm run checks` with `NX_DAEMON=false NX_USE_LOCAL=true`. The branch changed only zban records. Validation of RepeatedStatus grew 2.33× per doubling from 4× to 16×. The median CPU times at 1×, 4× and 16× were 4.707419, 6.386375 and 34.759291 ms, with 60 samples at each size. The host has two CPU classes. The failing run allowed both.

- [x] Determine whether the failure reproduces on ARM and whether validation does avoidable work on repeated Status rows. Preserve REQ-NEAR-LINEAR-SCALING and ADR-SCALING-CPU-TIME.

One full run on the four performance cores with `berth --exclusive taskset -c 4-7 pnpm run checks` passed all 33 release tests on unchanged code. That run does not establish whether core placement caused the failure.

## Summary of Changes

The 2.33× failure did not recur in six unpinned runs on this M1. Switching from performance to efficiency cores between 4× and 16× made the same assertion fail at 3.24× while user instructions grew 3.96× for four times the rows. Core placement can produce a failure. Neither original failure has a placement trace, so the causes remain unknown.

### Release measurements

The native implementation and performance sources at 8badea7 match 9df9687 and 8919028. Before measuring, I fixed six blocks of both cases under `berth --exclusive` on Linux aarch64 with Rust 1.100.0. Each block used all three placements once, in order UPE, PEU, EUP, UEP, EPU, PUE. U allowed CPUs 0–7, P used `taskset -c 4-7` and E used `taskset -c 0-3`.

A scratch copy of the release test isolated `Stress::generate(RepeatedStatus)` with `project validate --limit 1` and the seeded MCP `item_create` case with its usual file restoration. Both used the worktree release binary, cold process, CPU timer, interleaved sizes, warm-up, five-round look, 60-run extension and 2.3× assertion. I opened inherited Linux instruction counters before timing and read them afterwards. The counters started on child exec and excluded kernel work. The Firestorm and Icestorm PMUs (event 0x8c) cover CPUs 4–7 and 0–3 respectively. Every pinned sample registered instructions only on its assigned class.

Times are medians of six run medians in ms. Ranges give the minimum and maximum square root of the adjacent time ratio within each run. Counts are total timed samples at 1×, 4× and 16×.

| Case | CPUs | 1× | 4× | 16× | Growth 1×–4× | Growth 4×–16× | Samples |
| --- | --- | ---: | ---: | ---: | --- | --- | --- |
| Status | U | 2.063 | 5.460 | 21.336 | 1.613–1.718 | 1.966–1.990 | 140, 140, 85 |
| Status | P | 2.090 | 5.495 | 21.245 | 1.607–1.637 | 1.963–1.970 | 30, 30, 30 |
| Status | E | 5.115 | 14.947 | 60.666 | 1.701–1.713 | 2.007–2.018 | 30, 30, 30 |
| MCP | U | 8.013 | 23.424 | 84.707 | 1.687–2.239 | 1.438–1.909 | 360, 360, 195 |
| MCP | P | 7.738 | 22.650 | 83.960 | 1.702–1.715 | 1.924–1.930 | 85, 85, 85 |
| MCP | E | 17.968 | 54.259 | 200.301 | 1.733–1.744 | 1.916–1.923 | 30, 30, 30 |

All 18 unpinned Status samples at the median time ran entirely on P. Across all timed Status samples in U, 354 ran on P alone, six on E alone and five on both. Isolation and counter setup may affect scheduling.

In #116 the reviewer saw MCP grow 2.36× at 8919028 (8.0, 44.4, 84.6 ms, 60 runs each). Here 205 of 360 unpinned 4× calls used both classes. In block two the samples at the median times of 8.168, 40.932 and 84.680 ms ran 100%, 44.6% and 100% of their instructions on P. The 4× sample used 204.60 million instructions, against 204.59 million for the P median.

I also planned one deliberate switch per case before measurement. These controls changed affinity before the timer at the reported boundary. Both exceeded the limit.

| Case | Classes | Median CPU ms | Samples | Growth at switch | Median user instructions (millions) |
| --- | --- | --- | --- | ---: | --- |
| Status | P, P, E | 2.086, 5.774, 60.723 | 5, 60, 60 | 3.243× | 18.97, 73.06, 289.26 |
| MCP | P, E, E | 7.680, 54.827, 200.847 | 60, 60, 5 | 2.672× | 57.63, 204.59, 789.77 |

### Work and diagnostics

Status used 18.88–19.00, 72.96–73.37 and 289.09–289.87 million user instructions across all timed children. The checker visits each row once, looks up the first occurrence of the key and value by hash, checks the schema's status set and emits a finding for each duplicate. The CLI reported three reads, three hashes, one parse, one snapshot, two check steps and zero for the other counters at every size. Check steps count items and edges, so they cannot measure row growth alone.

I followed every JSON page at limit 100 separately. Each page had the same counters as limit 1 and exited 1. All 1,000, 4,000 and 16,000 extra rows produced `duplicate-row` errors for REQ-A on consecutive lines starting at 13 in `docs/p000000.mara.md`, with no warnings. This preserves REQ-INVALID-ROWS-REPORTED.

MCP used 32, 104 and 392 reads and hashes, 25, 97 and 385 parses, one snapshot and zero for the remaining counters. Neither case showed excess growth in work.

## Decisions made

- Keep validation and the scaling check unchanged. The placement controls explain how CPU time can cross the limit without excess work. The MCP control showed no distinct cost to pursue.

## Verification

- After merging 2b45f75, the worktree CLI found nothing to fix. Schema and project validation reported zero errors and warnings. The enforcement map and links show nine behavioral checks for scaling and two for invalid rows. The CPU timing decision requires no separate check.
- The new smoke test rejected the old Soufflé WebAssembly module. Rebuilding with Emscripten 6.0.12 and temporary Flex 2.6.4 passed the smoke test.
- With nextest 0.9.152, `NX_DAEMON=false` and `NX_USE_LOCAL=true`, both `pnpm run checks:fast` and unpinned `berth --exclusive pnpm run checks` passed. All 33 selected release tests passed without the Nx cache, including both scaling cases.
- The pre-merge suite also passed unpinned. Berth released a queued read-only Mara query after its 300-second wait near the end of that run. No such query overlapped the final run.
