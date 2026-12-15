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
- [ ] Set budgets from the first measurements, add direct checks and move REQ-TIME-BUDGETS to Accepted once the proof is in place.

See REQ-NEAR-LINEAR-SCALING, REQ-READS-DURING-VALIDATION.
