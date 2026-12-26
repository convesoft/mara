---
title: Report a failed call, a malformed answer and a daemon that did not end in the daemon's client
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:04:30Z
closed_at: 2026-12-26T08:24:09Z
---

Goal: the commands that start and ask the daemon report a failed system call, a malformed answer or a daemon that still runs, where they read each as success or as an absent daemon.

The ground is page text, not an item: section Lifecycle of `docs/daemon.mara.md`.

- mara-src-04/f12 and the `status` half of mara-src-04/f13: "`status` prints whether the daemon of the client's build runs, its process ID, the root of each open session, and how many operation requests it has run and answered since it started".
- mara-src-02/f8: "the client does not wait for it, and a start that fails does not fail the request", with REQ-FIRST-CALL-IN-PROCESS.
- mara-src-13/f3: "A client connects without blocking: while the daemon's queue of connections is full it tries again for at most 2 s, then serves its request in-process and starts no daemon".

The `stop` half of mara-src-04/f13 is a question for the maintainer, because the same section says that "a client whose connection closes after it asked for the stop reports the daemon stopped".

- [x] `status` and `start` refuse a malformed status answer with `io-error`
- [x] `status` reports a daemon that closes connections without an answer and still accepts them
- [x] A launcher of the daemon is started only when a thread can reap it
- [x] The client's connection reports failed `fcntl`, `poll` and `getsockopt` calls

## Summary of Changes

- `running` in `crates/mara/src/cli/daemon.rs` needs a valid `pid`, `sessions`, `served` and, where `http` is not null, each field of the listener. The error names the field. An absent `http` still means no listener.
- `status` asks again after a connection that closed without an answer, until a daemon answers or none accepts a connection, for at most the existing `ANSWER_TIMEOUT`. `start` still takes such a connection as no answer, because its loop reads the lock.
- `start_daemon` in `crates/mara/src/cli/client.rs` starts the launcher in the thread that reaps it and waits until it runs.
- `connect_within` and `wait_writable` in `crates/mara/src/daemon.rs` report failed `fcntl`, `poll` and `getsockopt` calls, and `poll` goes on after `EINTR`.

## Proof

- `berth --exclusive pnpm run checks` exits 0 at `fb2821f0`: 1084 nextest and 253 Vitest cases, against 1078 and 253 at the base `380fbf37`. No case name is lost. `verification-changes` and `test-changes` return only their complete rows.
- The five tests of `crates/mara/tests/daemon/answers.rs` ran on the code of the base. The three that expect a new report or a second request failed there: `status` printed process 0, or "No daemon of this build runs". The other two passed there and hold the tolerated cases.
- Three calls fail only on a broken machine, and no test of that failure stays. A temporary switch made each fail on both versions. A reaper thread that cannot start left a zombie of the launcher under `mara mcp`, and now starts no launcher. The request still runs in-process, which "a loaded addon starts no daemon of a mara that replaced its own" drives from another cause. A failed `F_SETFD` was ignored, and now gives `io-error` in `status` and an in-process request, which `a_client_whose_connection_is_not_accepted_runs_in_process` drives. A failed `poll` read as a timeout, and now gives its own error.

## Ruled out

- Proof of the end by the daemon's lock: `status` would take the lock for a moment or create it, and could race a `start`.
- A check of the answer's `version`: an answer of another release with the same fields would become unreadable.
- The same check in `stop`: mara-cxa3hz asks the maintainer, because the daemon page states the present behavior.

## Changes after the review of `925b5c10`

- The 10 s of `status` run from the first connection that closed. Counted from the start, a slow first request could use them up, and `status` then reported a daemon that had just ended as an error without another try.
- An `error` field that is no text is named as malformed.
- The test of a daemon that ends before it answers waits for the request, where it slept, and closes the socket after the connection. No test holds the start of the 10 s, because the first request would have to last almost 10 s after a slow connection.
