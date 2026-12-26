---
title: per_row_growth_per_doubling failed once in three runs of the performance test run alone
status: todo
type: bug
discovered_from: mara-969hnj
created_at: 2026-12-24T19:53:55Z
---

Goal: `scaling::per_row_growth_per_doubling` in `crates/mara/tests/performance/scaling.rs` does not fail without a change to the code it measures.

Context: on 2026-12-24, at commit 565b92a plus the upgrade of nx-rust to 1.0.0-rc.6, which changes no code under test, `berth --exclusive pnpm nx run mara:test:performance --skip-nx-cache` failed once and then passed twice, on a 32-thread machine.

The failure, at `scaling.rs:421`:

```
mara project validate on RepeatedRelation grows 2.31× per doubling from 4× to 16×; median CPU time and timed runs per size [(1, 3.18595ms, 60), (4, 9.63291ms, 60), (16, 51.32304ms, 60)]
```

The other 50 tests of that run passed. The run was the first after a full build of the performance configuration, right after `pnpm run checks:fast`; the two passing runs followed at once. Not known: whether another session's work ran beside it despite the exclusive queue, and whether the first timed runs after a build are slower.

- [ ] Find whether the growth of `RepeatedRelation` from 4× to 16× is near its limit in every run, or was an outlier
- [ ] If the measurement is noisy, make it robust without loosening the limit; if the growth is real, fix it

Seen again on 2026-12-26 on an 8-core arm64 laptop, at commit 50f1dafc, under `berth --exclusive`. Two full runs of the release performance suite both failed this test: `RepeatedType` at 2.45× from 1× to 4×, and `RepeatedStatus` at 2.48× from 4× to 16×. The first also failed `results::results_read_growth_per_doubling` at 2.49×. Run alone, this test passed 5 of 5 times, so the failure appears when the other tests of the suite run beside it.
