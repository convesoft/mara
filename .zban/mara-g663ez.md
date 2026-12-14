---
title: Handle daemon loss and process cleanup without replaying requests
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-q5zvee
discovered_from: mara-b76x4g
created_at: 2026-11-21T12:54:29Z
---

Goal: `client::after_a_daemon_is_killed_the_next_read_runs_in_process_and_starts_another` (`crates/mara/tests/daemon/client.rs:274`) passes every time.

Context: Seen once during `cargo test --workspace --locked` at `b7e4bc6` plus mara-b76x4g's change, which does not touch the daemon or `item list`. The next run passed. `item list` exited with status 1 and `daemon-lost`: "the daemon (process …) gave no answer to `item list`: its answer could not be read: Connection reset by peer (os error 104)". The read reached a daemon that was dying or had just been killed, and the test expects it to run in process. Either the client takes a reset on a fresh connection for a lost daemon, or the test kills the daemon while a connection is still being accepted.

- [ ] Distinguish loss before dispatch from a reset after the daemon received the request. A reset before the first reply byte does not authorize replay after dispatch. Follow `docs/daemon.mara.md#lifecycle`.
- [ ] Make the test deterministic

Seen again on 2026-11-22 in `pnpm run checks` at 60043d1 (mara-a57pzn, a docs-only change), with the same `daemon-lost` message; the previous run on the same code passed.

## mara-q5zvee

On failed exchange setup, reap the child even when kill fails and assert the exact lost-daemon diagnostic in stop tests.

- [ ] Reap the child whether or not `kill` succeeded, and report the thread-start fault
- [ ] The two stop tests require `daemon-lost`

See REQ-FIRST-CALL-IN-PROCESS, REQ-PROGRAM-FAULTS-REPORTED, ADR-SOUFFLE-AS-PROCESS.
