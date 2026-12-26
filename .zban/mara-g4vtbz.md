---
title: A lasting watcher failure makes the daemon check every input again ten times a second
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:33Z
---

If reading file events fails and keeps failing, the daemon marks every project for a full check every 100 ms for as long as the failure lasts. It then uses CPU and disk without end, and no message says why.

There is no command that shows it. The path at `ac3da879`: `run` in `crates/mara/src/watch.rs:301-332` calls `everything_changed`, sleeps 100 ms and polls again, without a bound or a growing delay. The test of pull request 418 covers a failure that ends.

See REQ-NEVER-STALE and ADR-ON-DEMAND-DAEMON in [daemon](../docs/daemon.mara.md), and REQ-WORK-FOLLOWS-CHANGE in [performance](../docs/performance.mara.md).

Checked: read at `ac3da879`, not reproduced. How often the kernel gives such a lasting failure is not known.

- [ ] The delay between two full checks grows up to a stated bound while the failure lasts, and starts again after a success
- [ ] Requests still get fresh answers meanwhile
- [ ] A test with a simulated failure that lasts counts the checks
