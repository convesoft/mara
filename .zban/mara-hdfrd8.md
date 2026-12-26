---
title: The interrupt tests pass even when Mara ignores the signal until its time limit
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-vday9w
created_at: 2026-12-25T15:41:52Z
---

The tests that check that Ctrl-C and SIGTERM stop an evaluation would still pass if Mara went on until the time limit of the evaluation. A change that makes users wait up to that limit after Ctrl-C would therefore not be caught. No fault of Mara itself is known here, only the gap in the tests.

There is no command that shows it without a changed `mara`. The path through the code at `11355cbd`, with the check `if interrupt::pending()` (`crates/mara/src/rules.rs:418-425`) taken out:

1. The handler still records the signal, and the loop runs on until `started.elapsed() >= deadline` (`crates/mara/src/rules.rs:431-437`). `long_project` sets this to 30 s (`crates/mara/tests/programs/interrupt.rs:60-64`).
2. Mara then stops Soufflé, removes its private directory and ends by the recorded signal.
3. `mara.wait()` at `crates/mara/tests/programs/interrupt.rs:43` waits without a limit. Then the signal matches, no process is left and the temporary directory is empty, so every assertion holds.

`.config/nextest.toml` sets no `slow-timeout`, and no other test uses the interrupt path. The cases with SIGKILL are not affected.

See REQ-EVALUATION-TIME-LIMIT in [evaluation](../docs/rules/evaluation.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Traced through the code by the audit's second check, not reproduced. The files named are unchanged on `main` at `dd96849d`.

- [ ] The tests fail when `mara` does not end well before the time limit of the evaluation after SIGTERM, SIGINT and SIGHUP, from the CLI and the MCP server
- [ ] With `interrupt::pending()` taken out in a separate build, the tests fail

Partly done by pull request 404: `ended` in `crates/mara/tests/programs/interrupt.rs` now gives `mara` at most 10 s after the signal, below the limit of 30 s of the evaluation. Checked at `ac3da879` with `interrupt::pending()` taken out of `crates/mara/src/rules.rs`: `a_signal_to_the_cli_ends_the_evaluation` and `a_signal_to_the_mcp_server_ends_the_evaluation` both fail with `mara outlived signal 15`. That does the second task.

Left of the first task: the test of the MCP server sends only SIGTERM and SIGKILL, not SIGINT and SIGHUP.
