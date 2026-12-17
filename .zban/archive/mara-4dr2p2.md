---
title: Run nightly scaling checks and establish performance budgets
status: done
type: task
parent: mara-qzp1gd
related:
  - mara-hh81bw
created_at: 2026-11-14T11:05:37Z
closed_at: 2026-12-17T08:15:33Z
---

Verify REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE on the hosted runners. Check REQ-TIME-BUDGETS and REQ-READS-DURING-VALIDATION on `omahawk` before releases. Follow [Measure work and scaling](../../docs/performance.mara.md#measure-work-and-scaling).

- [x] Schedule advisory CPU growth measurements and all ignored 64× work-counter tests on Linux x64 and arm64 in [Nightly performance](../../.github/workflows/performance.yml). Keep the required checks in ADR-CI-CHECKS.
- [x] Document the [manual Hyperfine run](../../docs/performance.mara.md#measure-wall-time-on-omahawk) and record the reference baseline below.
- [x] Set budgets from the first measurements, add direct checks and move REQ-TIME-BUDGETS to Accepted once the proof is in place.
- [x] Record the first successful scheduled Nightly performance run on `main` and its commit. Verify that each architecture passed all CPU growth and ignored 64× work-count tests selected at that commit.

If a 16× post-edit read exceeds its budget, profile the snapshot rebuild. Reopen mara-hh81bw if the rebuild caused the miss.

## Reference baseline

On 2026-12-15, the first complete run on `omahawk` passed all 25 timed requests at 16×. The five 64× reads also returned the edited title. Two earlier attempts stopped before sampling because the test cleared Hyperfine's search path, then used conflicting output flags. No timed requests failed.

Linux 7.3.6-17-omarchy, Ryzen 9 9950X3D, performance governor, CPUs 0-7 on eight cores sharing 96 MiB of L3. Base `f977beb`, release build, seed `0x4D415241`, Hyperfine 2.0.0, five interleaved rounds. Times in milliseconds, in run order.

| Request | Samples | Median | Range |
| --- | --- | --- | --- |
| Cold get | 58.984, 59.682, 59.620, 59.070, 60.079 | 59.620 | 58.984–60.079 |
| Settled get | 1.722, 1.724, 1.472, 1.345, 1.426 | 1.472 | 1.345–1.724 |
| Cold validation | 142.244, 140.748, 141.450, 140.687, 138.280 | 140.748 | 138.280–142.244 |
| Get after edit | 13.328, 16.779, 16.222, 16.529, 16.882 | 16.529 | 13.328–16.882 |
| Get after edit at 64× | 48.948, 52.297, 51.940, 52.582, 52.113 | 52.113 | 48.948–52.582 |
| Get during validation | 1.869, 1.655, 1.762, 1.751, 1.674 | 1.751 | 1.655–1.869 |

The daemon served 27 requests, including two initial reads and five background validations. The same Soufflé child ran before and after each concurrent read. Every edit caused one parse and one snapshot build. The 16× reads met the target, so mara-hh81bw stays closed.

A separate five-round profile timed daemon CPU for a post-edit read and then rebuilt the changed snapshot from its parsed documents. Median daemon CPU took 12.36 ms at 16× and 45.05 ms at 64×. The isolated `SnapshotInputs::build` took 4.93 ms (4.82 to 4.98) and 35.66 ms (35.35 to 35.87) respectively. These samples exclude validation and use a separate process for the isolated build.

## Manual check after #128

On 2026-12-15 at `e658085` with the same host, CPU placement, governor, seed and Hyperfine version as the baseline, both 64× counter tests passed. One reference run passed all 25 budgeted requests and five diagnostic reads. The table shows milliseconds in run order.

| Request | Samples | Median | Range |
| --- | --- | --- | --- |
| Cold get | 60.402, 59.785, 59.866, 59.554, 60.676 | 59.866 | 59.554–60.676 |
| Settled get | 1.399, 1.641, 1.375, 1.228, 1.420 | 1.399 | 1.228–1.641 |
| Cold validation | 141.455, 141.848, 142.829, 141.286, 139.499 | 141.455 | 139.499–142.829 |
| Get after edit | 13.700, 16.034, 16.517, 16.119, 17.164 | 16.119 | 13.700–17.164 |
| Get after edit at 64× | 48.703, 52.945, 54.181, 52.586, 52.944 | 52.944 | 48.703–54.181 |
| Get during validation | 1.691, 1.604, 1.653, 1.565, 1.806 | 1.653 | 1.565–1.806 |

The workflow's nextest filters selected 11 CPU growth tests and both 64× counter tests locally. Neither selection included `reference_budgets`.

## Decisions made

- Keep the starting limits in REQ-TIME-BUDGETS for ADR-REFERENCE-MACHINE. Check each sample, including the first after an edit. A median alone could hide a miss.
- Use `get` of the first item so the returned title proves freshness. Cold calls bypass the daemon and leave the filesystem cache intact. The 64× edit is diagnostic.
- The maintainer chose manual Hyperfine checks on the release commit under ADR-COUNTERS-GATE-PULL-REQUESTS. Hosted checks already cover scaling and work counts on both architectures. Only `omahawk` measures the absolute budgets, so it needs no nightly runner.
- Close the scheduling check on the first successful `schedule` run. The earlier [`workflow_dispatch` run](https://github.com/convesoft/mara/actions/runs/49755803987) satisfied the hosted performance prerequisite for package verification under mara-jgtxk5 and for the 0.4.0 release checklist under mara-etqkgf. Package verification (mara-a4m588) is complete.

## Summary of changes

GitHub created the [first scheduled Nightly performance run](https://github.com/convesoft/mara/actions/runs/49809462801) on `main` at 2026-12-16 13:36:35 UTC (event `schedule`, attempt 1). Both hosted jobs passed at [`5e29223652ebbddbaadc22f512ca9b7542688c40`](https://github.com/convesoft/mara/commit/5e29223652ebbddbaadc22f512ca9b7542688c40).

| Ubuntu 22.04 job | CPU growth | Ignored 64× work counts |
| --- | --- | --- |
| [x64](https://github.com/convesoft/mara/actions/runs/49809462801/job/153462329941) | 15/15 passed | 3/3 passed |
| [arm64](https://github.com/convesoft/mara/actions/runs/49809462801/job/153462330439) | 15/15 passed | 3/3 passed |

The results match the [workflow](https://github.com/convesoft/mara/blob/5e29223652ebbddbaadc22f512ca9b7542688c40/.github/workflows/performance.yml) and [nextest filters](https://github.com/convesoft/mara/blob/5e29223652ebbddbaadc22f512ca9b7542688c40/.config/nextest.toml) at that commit. Inverting the CI filter selected all 15 `_growth_per_doubling` tests. The ignored `_64x` selection covered `cold_counts_64x`, `hub_counts_64x` and `snapshot_counts_64x`. Neither step selected `reference_budgets`.
