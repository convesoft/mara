---
title: A browser test of the work counters fails when the machine is busy
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-gddmkt
created_at: 2026-12-26T11:29:32Z
---

`mara::hosts browser_work_counters` counted 2 program runs where 1 is expected, once, on a busy machine and code that did not change. Alone it passed.

There is no command that shows it every time. The likely path at `ac3da879`, inferred from the code:

1. A program run in the browser has a wall-clock limit. On a busy machine the run can reach it.
2. A stopped run is not kept, so the next request runs the program again.
3. `stats` in `crates/mara/tests/hosts/node/browser/work_counters.test.ts:28-33` also takes the counters of a call that failed. The first failure is therefore not seen, and only the count of the second call is wrong.

`limits.test.ts` in the same directory raises the limit of its long programs for this reason.

The daemon tests whose counts rise under load are in mara-gddmkt. They depend on the file watcher, which a browser does not have.

See REQ-WORK-FOLLOWS-CHANGE in [performance](../docs/performance.mara.md) and REQ-BROWSER-LOCAL-WORKSPACE in [hosts](../docs/hosts.mara.md).

Checked: the failure was seen in a pull request of the cleanup and not reproduced here. The code was read at `ac3da879`.

- [ ] A call that fails where the test expects success fails the test with its error
- [ ] The cause is confirmed with a short time limit instead of a busy machine
- [ ] The test passes repeatedly while other processes compete for its CPUs, and this issue holds the commands and the number of runs
- [ ] No expected count gets looser
