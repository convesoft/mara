---
title: Report a failed call, a malformed answer and a daemon that did not end in the daemon's client
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:04:30Z
---

Goal: the commands that start and ask the daemon report a failed system call, a malformed answer or a daemon that still runs, where they read each as success or as an absent daemon.

The ground is page text, not an item: section Lifecycle of `docs/daemon.mara.md`.

- mara-src-04/f12 and the `status` half of mara-src-04/f13: "`status` prints whether the daemon of the client's build runs, its process ID, the root of each open session, and how many operation requests it has run and answered since it started".
- mara-src-02/f8: "the client does not wait for it, and a start that fails does not fail the request", with REQ-FIRST-CALL-IN-PROCESS.
- mara-src-13/f3: "A client connects without blocking: while the daemon's queue of connections is full it tries again for at most 2 s, then serves its request in-process and starts no daemon".

The `stop` half of mara-src-04/f13 is a question for the maintainer, because the same section says that "a client whose connection closes after it asked for the stop reports the daemon stopped".

- [ ] `status` and `start` refuse a malformed status answer with `io-error`
- [ ] `status` reports a daemon that closes connections without an answer and still accepts them
- [ ] A launcher of the daemon is started only when a thread can reap it
- [ ] The client's connection reports failed `fcntl`, `poll` and `getsockopt` calls
