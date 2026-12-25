---
title: Handle daemon loss and process cleanup without replaying requests
status: done
type: bug
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-q5zvee
discovered_from: mara-b76x4g
created_at: 2026-11-21T12:54:29Z
closed_at: 2026-12-25T12:36:18Z
---

Goal: `client::after_a_daemon_is_killed_the_next_read_runs_in_process_and_starts_another` (`crates/mara/tests/daemon/client.rs:274`) passes every time.

Context: Seen once during `cargo test --workspace --locked` at `b7e4bc6` plus mara-b76x4g's change, which does not touch the daemon or `item list`. The next run passed. `item list` exited with status 1 and `daemon-lost`: "the daemon (process …) gave no answer to `item list`: its answer could not be read: Connection reset by peer (os error 104)". The read reached a daemon that was dying or had just been killed, and the test expects it to run in process. Either the client takes a reset on a fresh connection for a lost daemon, or the test kills the daemon while a connection is still being accepted.

- [x] Distinguish loss before dispatch from a reset after the daemon received the request. A reset before the first reply byte does not authorize replay after dispatch. Follow `docs/daemon.mara.md#lifecycle`.
- [x] Make the test deterministic

Seen again on 2026-11-22 in `pnpm run checks` at 60043d1 (mara-a57pzn, a docs-only change), with the same `daemon-lost` message; the previous run on the same code passed.

## mara-q5zvee

On failed exchange setup, reap the child even when kill fails and assert the exact lost-daemon diagnostic in stop tests.

- [ ] Reap the child whether or not `kill` succeeded, and report the thread-start fault
- [ ] The two stop tests require `daemon-lost`

See REQ-FIRST-CALL-IN-PROCESS, REQ-PROGRAM-FAULTS-REPORTED, ADR-SOUFFLE-AS-PROCESS.

## Summary of Changes

- Pull request #128 (`d78167ac`) removed the race in the test. `leave_stale_socket` now waits until the killed daemon's socket refuses connections.
- `crates/mara/src/cli/client.rs` runs a request in process only when its frame was not written in full or the daemon answers that it refused it and ran nothing. Otherwise a lost daemon gives `daemon-lost` and nothing is replayed, as `docs/daemon.mara.md#lifecycle` says. `a_read_whose_daemon_is_killed_fails_with_daemon_lost` tests it.

Proof: `cargo nextest run --locked -p mara -E 'binary_id(=mara::daemon) & (test(after_a_daemon_is_killed_the_next_read) | test(a_read_whose_daemon_is_killed_fails_with_daemon_lost))'` passes, 2 of 2, once and without load. No issue in the archive records a later failure of the test.

Dropped with the maintainer's agreement on 2026-12-25, so the two tasks of mara-q5zvee stay unchecked:

- `spawn_and_wait` in `crates/mara/src/rules.rs` still returns without reaping the child when `kill` itself fails.
- One of the two stop tests in `crates/mara/tests/daemon/caller.rs` still accepts "the daemon stops" beside `daemon-lost`.
