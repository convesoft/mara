---
title: The convert, init and code suites do not notice when a test's mara loses its isolation
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:35Z
---

The Rust tests start `mara` without a daemon and with their own temporary directory. If a change to a shared helper dropped that, tests could use a daemon that the user runs, or leave files in the user's temporary directory, and the suites `convert`, `init` and `code` would still pass. No such fault is known.

Break it to see it:

- Remove `.env("MARA_NO_DAEMON", "1")` from `crates/mara/tests/support/command.rs`. The suites `convert` and `init` pass. Seven tests of `authoring` and `fix` fail, which mara-gmx0ak lists.
- Remove `.env("TMPDIR", ..)` from `client` in `crates/mara/tests/code/main.rs`. The suite `code` passes.

See ADR-TEST-SUPPORT-MODULES in [decisions](../docs/decisions.mara.md). AGENTS.md states the rule under "Repo invariants & sharp edges": tests never touch a daemon they did not start.

Checked: both breaks were made for pull requests of the cleanup and not repeated here. The helpers were read at `ac3da879`.

- [ ] A test of `convert` and one of `init` each fail when the helper leaves out `MARA_NO_DAEMON`
- [ ] A test of `code` fails when `mara mcp` loses its `TMPDIR`
- [ ] None of them starts a daemon for the real user
