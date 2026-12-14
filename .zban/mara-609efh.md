---
title: Keep daemon status reliable when startup creates the runtime directory
status: in-progress
type: bug
discovered_from: mara-5mafg9
created_at: 2026-12-14T11:52:21Z
---

A concurrent daemon start can make `daemon status` report an I/O error for a missing runtime directory just as the directory appears. See REQ-FIRST-CALL-IN-PROCESS, ADR-ON-DEMAND-DAEMON, ADR-DAEMON-PER-VERSION and [Lifecycle](../docs/daemon.mara.md#lifecycle).

On Linux x86_64 at a389ca4, `berth --exclusive pnpm run checks` failed in `mara::hosts library_daemon`. After the first cold read, the status poll at `crates/mara/tests/hosts/node/library/daemon.test.mjs:111` exited 1 and advised removing a directory it said did not exist.

In `crates/mara/src/daemon.rs`, `Runtime::check` calls `private_directory` and then checks the metadata again after a failure. If startup creates the directory between those reads, the second read succeeds and the method returns the stale error from the first.

- [ ] Handle a missing directory from one observation and retain the ownership, mode and symlink checks.
- [ ] Exercise status during startup and verify the Node cold read still opens the daemon session.
