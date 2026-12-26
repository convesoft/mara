---
title: No test covers the full rescan after the watcher's queue overflows
status: todo
type: task
tags:
  - slop-audit
created_at: 2026-12-26T11:29:33Z
---

Many changes at once can overflow the queue of file events that the kernel keeps for the daemon. The daemon then has to check every input again, or its answers stay stale. The page [daemon](../docs/daemon.mara.md) promises this, but no test would notice if it stopped working. No fault is known.

The branch is `IN_Q_OVERFLOW` in `read_events` (`crates/mara/src/watch.rs:369-371`). Pull request 418 added a test of a failing `poll`, which reaches the same rescan by another way.

The overflow can be made by hand: stop the daemon with `SIGSTOP`, create 10,000 files in a watched directory, and continue it with `SIGCONT`. The size of the queue is in `/proc/sys/fs/inotify/max_queued_events`, 16,384 by default, and each file gives more than one event.

See REQ-NEVER-STALE in [daemon](../docs/daemon.mara.md).

Checked: read at `ac3da879`. The overflow by hand was made for pull request 418 and not repeated here.

- [ ] A test fails when the overflow branch does nothing
- [ ] It does not change a setting of the machine, and either stays below a few seconds or hands the event to `read_events` itself
