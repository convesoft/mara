---
title: The reference benchmark misses its 20 ms read limit in some runs
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-4dr2p2
created_at: 2026-12-26T11:29:33Z
---

On the reference host, a read right after an edit took longer than the 20 ms that REQ-TIME-BUDGETS allows in 5 of 18 runs of `warm_scaling::budgets::reference_budgets`, for example 22 ms. An earlier baseline had a maximum of 17.2 ms. It is not known whether reads became slower or other work on the machine slowed them.

Run it as the page [performance](../docs/performance.mara.md) says, on the reference host:

```sh
berth --exclusive taskset -c 0-7 cargo test --release --package mara --test performance -- --ignored reference_budgets --nocapture
```

The machine was busy with other work, although the runs were under `berth --exclusive`, which holds back only other Berth commands. 4 of 14 runs with the test of pull request 409 missed the limit, and 1 of 4 with the test before it. So that change is not the cause.

The test can also stop because Soufflé ends before the read finishes, and then it says nothing about the limit. That happened once with each version.

See REQ-TIME-BUDGETS and REQ-READS-DURING-VALIDATION in [performance](../docs/performance.mara.md). mara-4dr2p2 names the rebuild of the snapshot as the first thing to profile when the limit is missed.

Checked: the numbers are from pull request 409. This issue did not repeat them, because the reference host was not free.

- [ ] Ten runs on the quiet reference host show whether the limit is missed there
- [ ] If it is, the cause of the slower read is found and fixed. If not, the test refuses a busy machine and says so
- [ ] A run in which Soufflé ends too early is repeated or reported as no measurement
- [ ] The limit stays at 20 ms
