---
title: Two idle tests of the daemon do not check which session ends
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:34Z
---

The daemon drops the session of a project that nobody used for a while. Two tests of this accept more than they should:

- `the_listener_outlives_the_idle_period_and_ends_with_stop` (`crates/mara/tests/daemon/browser.rs:913`) waits until no session is open. It never checks that the open one was that of project A, so a session of another directory would pass.
- The test of two projects in `crates/mara/tests/daemon/fresh.rs:379-387` accepts that the session of B is missing once 4 s have passed since A was used.

In an optimized build the first one also skips its idle part, because the shorter idle period exists only in a debug build.

There is no command that shows it. It takes a daemon that is broken on purpose.

See ADR-ON-DEMAND-DAEMON in [daemon](../docs/daemon.mara.md).

Checked: read at `ac3da879`. The author of pull request 389 left both alone because a stricter check can fail on a slow machine.

- [ ] The first test checks that the session is that of project A, before the idle period can pass
- [ ] The second one repeats a run that was too slow, or this issue says why the excuse has to stay
