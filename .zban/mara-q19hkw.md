---
title: A test of daemon status hangs when the command ends before it connects
status: todo
type: bug
priority: low
tags:
  - slop-audit
related:
  - mara-36t64a
created_at: 2026-12-26T11:29:35Z
---

`status_reports_a_daemon_that_ends_before_it_answers_as_absent` (`crates/mara/tests/daemon/answers.rs:202-214`) waits in `listener.accept()` without a limit. If `mara daemon status` fails before it connects, the test never ends, and the output of the command is not shown.

To see it, let `daemon status` exit at its start in a changed build and run the test.

`.config/nextest.toml` sets no `slow-timeout`, so nothing else ends the test.

See ADR-ON-DEMAND-DAEMON in [daemon](../docs/daemon.mara.md).

Checked: read at `ac3da879`, not reproduced.

- [ ] The test fails with the output of the command when the command ends without connecting
