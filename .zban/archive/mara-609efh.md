---
title: Keep daemon status reliable when startup creates the runtime directory
status: done
type: bug
discovered_from: mara-5mafg9
created_at: 2026-12-14T11:52:21Z
closed_at: 2026-12-14T12:51:11Z
---

A concurrent daemon start can make `daemon status` report an I/O error for a missing runtime directory just as the directory appears. See REQ-FIRST-CALL-IN-PROCESS, ADR-ON-DEMAND-DAEMON, ADR-DAEMON-PER-VERSION and [Lifecycle](../../docs/daemon.mara.md#lifecycle).

On Linux x86_64 at a389ca4, `berth --exclusive pnpm run checks` failed in `mara::hosts library_daemon`. After the first cold read, the status poll at `crates/mara/tests/hosts/node/library/daemon.test.mjs:111` exited 1 and advised removing a directory it said did not exist.

In `crates/mara/src/daemon.rs`, `Runtime::check` calls `private_directory` and then checks the metadata again after a failure. If startup creates the directory between those reads, the second read succeeds and the method returns the stale error from the first.

- [x] Handle a missing directory from one observation and retain the ownership, mode and symlink checks.
- [x] Exercise status during startup and verify the Node cold read still opens the daemon session.

## Decisions made

- Treat a missing `mara/` as no daemon for this call. A later call can see the directory that startup creates. A missing base still makes the daemon unavailable. See [ADR-ON-DEMAND-DAEMON](../../docs/daemon.mara.md#01M7BF6GS99YFG0VNDCJ1QQRCB).

## Summary of changes

- `Runtime::check` uses one metadata lookup for both existence and validation. The owner, mode, directory type and symbolic link checks still apply.
- On Linux x86_64, a temporary probe created `mara/` with mode 0700 immediately after the first lookup returned ENOENT. At 4a0dcdf, status looked twice and exited 1 with `io-error`. With the fix, status looked once and exited 0 with `running: false` and `unavailable: null`.
- `pnpm run checks:fast` passed all 27 tasks. The concurrent status test and invalid path cases passed. The Node `library_daemon` test observed the session after the cold read and the same daemon served a later read. The daemon work counters stayed at zero.
- Mara found nothing to fix. Schema and project validation passed. The enforcement map showed no missing required proof for accepted items.

- `berth --exclusive pnpm run checks` passed, including the WebAssembly build and lint checks and 33 release performance tests. Both daemon scaling tests passed.
