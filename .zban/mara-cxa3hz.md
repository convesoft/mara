---
title: Check in Blood that a daemon has ended when stop gets no answer
status: todo
type: task
tags:
  - slop-audit
  - blood
parent: mara-2h3wx1
discovered_from: mara-j9fkvv
created_at: 2026-12-26T08:04:39Z
---

**Question.** When the connection of `mara daemon stop` closes before an answer, should Mara check that the daemon has ended before it reports it stopped?

**Today.** `stop_daemon` in `crates/mara/src/cli/daemon.rs` takes the closed connection as proof. `accept` in `crates/mara/src/cli/daemon/server.rs` also closes a connection when it cannot start a thread for it, and then serves the next one. `stop` then prints "Stopped the daemon of this build" and exits 0 while the daemon still runs. This is the `stop` half of the audit finding mara-src-04/f13.

**What the project settles.** Section Lifecycle of `docs/daemon.mara.md` has two sentences that disagree in this case:

- "`stop` returns once the daemon has exited."
- "a client whose connection closes after it asked for the stop reports the daemon stopped."

**Options.**

1. Check. After a connection that closed without an answer, `stop` asks again until no daemon accepts a connection or one answers, for at most 10 s, and then fails with `io-error`. `mara daemon status` does the same since mara-j9fkvv. A daemon that did end before it answered is still reported stopped, with its process ID, as `stop_reports_a_daemon_that_ends_before_it_answers` requires. The second sentence would then read "a client whose connection closes after it asked for the stop reports the daemon stopped once it accepts no connection".
2. Keep the behavior and limit the first sentence to a daemon that answered.

**Recommendation.** Option 1. A script that replaces the binary or removes the runtime directory after `stop` relies on the first sentence. The normal path costs nothing, because the check runs only after a connection that closed without an answer. The case is rare: it needs a daemon that cannot start a thread, or a panic in the thread of the connection.

- [x] Choose an option.
- [ ] Build option 1 in Blood with a test, and change `docs/daemon.mara.md`.

## Decision of 2026-12-29

The maintainer approved the recommended option for the Blood version alone. Rust stays unchanged. ADR-PORT-APPROVED-DIFFERENCES records it. The daemon is on main, so this is a change of its own, with docs/daemon.mara.md.
