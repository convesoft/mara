---
title: Three helpers of the daemon tests hide the failure that they met
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:33Z
---

When one of these helpers fails, the test goes on with an empty or partial answer. It then fails somewhere else with a misleading message, or it leaves daemons running.

There is no command that shows it. At `ac3da879`:

- `watched` in `crates/mara/tests/daemon/watches.rs:19-41` reads the watches of a daemon from `/proc`. A failed read counts as no watch.
- The reader thread in `crates/mara/tests/daemon/mcp.rs:59-66` ends without a word when reading the server's output fails. The test sees only a missing answer.
- `Daemons::kill` in `crates/mara/tests/support/daemons.rs:122-160` ignores a failed `kill`, and after 10 s it stops without saying that daemons still run. It reports only failed reads of `/proc`.

See ADR-ON-DEMAND-DAEMON in [daemon](../docs/daemon.mara.md).

Checked: read at `ac3da879`, not reproduced.

- [ ] Each helper fails with the path or process and the error. A process that has ended meanwhile is no failure
- [ ] `Daemons::kill` names the daemons that still run after its deadline, and does not panic during another panic
