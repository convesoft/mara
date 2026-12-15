---
title: Run nightly scaling checks and establish performance budgets
status: in-progress
type: task
parent: mara-qzp1gd
related:
  - mara-hh81bw
created_at: 2026-11-14T11:05:37Z
---

Run nightly checks for REQ-WORK-FOLLOWS-CHANGE and measure REQ-TIME-BUDGETS. The latter remains Draft until measurements support it. Follow `docs/performance.mara.md#measure-work-and-scaling`.

Use the Linux reference host `omahawk` (AMD Ryzen 9 9950X3D). Run benchmarks with `berth --exclusive taskset -c 0-7` after checking the topology in `docs/performance.mara.md`. Continue running required counter cases locally before handoff and integration. CI covers ordinary checks and the native and WebAssembly builds (mara-1avrq4 and mara-xsm8w6). Publishing belongs to mara-a3aq0n and mara-chjvk9.

- [ ] Schedule both ignored 64× work-counter tests nightly. Keep the existing scaling and counter checks in CI.
- [ ] Run `hyperfine` nightly on the reference host. Include a read during a long validation (mara-p27z9t) and a warm daemon read after a one-document edit at 16× and 64×. If the read exceeds its budget, profile the snapshot rebuild. Reopen mara-hh81bw if the rebuild is responsible.
- [x] Set budgets from the first measurements, add direct checks and move REQ-TIME-BUDGETS to Accepted once the proof is in place.

See REQ-NEAR-LINEAR-SCALING, REQ-READS-DURING-VALIDATION.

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

## Decisions made

- Keep the starting limits in REQ-TIME-BUDGETS for ADR-REFERENCE-MACHINE. Check each sample, including the first after an edit. A median alone could hide a miss.
- Use `get` of the first item so the returned title proves freshness. Cold calls bypass the daemon and leave the filesystem cache intact. The 64× edit is diagnostic.
- Select the reference timing test separately from the two 64× counter tests. Shared PR runners keep the counter and scaling checks in ADR-COUNTERS-GATE-PULL-REQUESTS. The runner and schedule remain undecided.
