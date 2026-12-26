---
title: No test notices when a test's mara loses its isolation from the user's machine
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:35Z
---

The Rust tests start `mara` without a daemon and with their own temporary directory. If a change to a shared helper dropped that, tests could use a daemon that the user runs, or leave files in the user's temporary directory, and the suites would still pass. No such fault is known.

Break it to see it:

- Remove `.env("MARA_NO_DAEMON", "1")` from `crates/mara/tests/support/command.rs`. The suites `convert` and `init` pass.
- Remove `.env("TMPDIR", ..)` from `client` in `crates/mara/tests/code/main.rs`. The suite `code` passes.

AGENTS.md states the rule under "Repo invariants & sharp edges": tests never touch a daemon they did not start.

Checked: both breaks were made for pull requests of the cleanup and not repeated here. The helpers were read at `ac3da879`.

- [ ] One test per shared helper fails when the helper leaves out `MARA_NO_DAEMON` or `TMPDIR`
- [ ] It does not start a daemon for the real user
