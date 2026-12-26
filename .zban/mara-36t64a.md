---
title: Two daemon tests wait without a limit for a client to end
status: todo
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T11:29:32Z
---

When the daemon or its client hangs, two tests of the `daemon` suite hang with it instead of failing. A run then stands still until someone stops it, because `.config/nextest.toml` sets no `slow-timeout`.

There is no command that shows it without a broken daemon. At `ac3da879` both loops remove the pause file until the client ends and have no deadline:

- `crates/mara/tests/daemon/deadlines.rs:87-90`, in `a_request_that_runs_longer_than_the_silence_bound_is_answered`
- `crates/mara/tests/daemon/watches.rs:168-171`, in the test of an edit during a paused sync

The daemon tells a waiting client regularly that it still runs, so the client's own limit does not end the wait. Both loops also ignore a failed removal. `Paused::release_all` in `crates/mara/tests/daemon/writes.rs` shows a loop with a deadline.

See ADR-ON-DEMAND-DAEMON in [daemon](../docs/daemon.mara.md).

Checked: read at `ac3da879`, not reproduced.

- [ ] Both loops fail after a deadline and print what the client wrote
- [ ] A failed removal is reported, except for a file that is not there
