---
title: mara daemon start reports success for a daemon whose threads never started
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:01:37Z
closed_at: 2026-12-26T08:23:12Z
---

## Goal

`mara daemon start` reports success only for a daemon that can serve.

## Context

Unit `fix:mara-src-daemon-server` of the cleanup, three findings in `crates/mara/src/cli/daemon/server.rs` and `server/http.rs`.

- `mara-src-05/f1`: the daemon sends `ready` before it starts its signal thread and its accept threads. If one cannot start, the daemon exits with status 0 and `start` has already printed that it runs.
- `mara-src-05/f2`: the daemon ignores an error while it lists `/dev/fd`, so it can keep descriptors of its caller open without a word.
- `mara-src-05/f7`: the accept thread for browsers ends silently when its socket cannot be made nonblocking.

No accepted requirement or decision states the behavior of the first two fixes. Their ground is text of `docs/daemon.mara.md`, section Lifecycle: "`daemon start` takes the lock and forks the daemon, which keeps it, starts a new session (`setsid`), points its standard streams at `/dev/null`, closes every other descriptor it inherited but the socket of its listener for browsers, and listens; `start` then returns." The tests therefore carry no `@mara` marker.

## Tasks

- [x] `start` fails with the cause and status 1 when a thread of the daemon cannot start, and leaves no socket
- [x] `start` fails with the cause when the daemon cannot list its descriptors
- [x] `mara-src-05/f7` is applied, or skipped with its reason

## Summary of Changes

- `mara-src-05/f1`: `serve` starts the signal thread and the accept threads first and reports `ready` after that. When one cannot start, the daemon takes no new request, removes its socket, reports `error: cannot start a thread: <cause>` and exits with status 1.
- `mara-src-05/f2`: `detach` returns an error of an entry of `/dev/fd`, which `start` reports as "cannot detach". Names that are no number are still ignored.
- `mara-src-05/f7`: skipped, `needs a fault hook`. No existing test drives an error of `server::bind` ("cannot listen for browsers"). The fix would move `set_nonblocking(true)?` into `http::bind`, where `start` reports its error as `io-error`.

Both fixes use the `error: ...` report of a failed start, which `a_start_that_fails_after_binding_leaves_no_socket` drives from another cause.

Proof, before and after:

- Threads: `RUST_MIN_STACK=4611686018427387904 mara daemon start`. `main` printed "Started the daemon" with status 0, and no daemon ran. Now status 1 and "the daemon could not start: cannot start a thread: Resource temporarily unavailable (os error 11)". The new test `a_start_whose_daemon_cannot_start_its_threads_fails_and_leaves_nothing` keeps this case. A temporary switch made only the browser thread fail, after the other two had started, with the same message, status and no socket left.
- Descriptors: a temporary switch made each entry fail with EIO. On `main` the start succeeded and the daemon kept descriptor 9 of its caller. Now status 1 and "cannot detach: Input/output error (os error 5)". No test stays for this source.

`berth --exclusive pnpm run checks` passes with 1,079 nextest cases (1,078 before, one new) and 253 Vitest cases, and 49 performance tests. The daemon suite passed 10 of 10 runs in a row, 91 tests each. `verification-changes` and `test-changes` return only their `complete` rows.

Ruled out: a new test hook in the product, and applying f7 without a test that drives its path.

## Review

The first review of pull request 415 found that a failed start could hang. The thread for clients started before the one for browsers, so the daemon could admit a write that waits on a project lock, and the failure waited for that write. The thread for clients now starts last, so no client's request is admitted before every thread runs.

Proof: a temporary switch let the browser thread, then the client thread, fail after one second while a write and a second `daemon start --http` waited. Each time the start failed right after that second with the cause, and the second start started its own daemon. The waiting write failed with `daemon-lost`, as the daemon page says for a daemon that ends before it answers.

Checks on this code: the daemon suite passed 10 of 10 runs in a row, 91 tests each. `pnpm run checks` passed all but `results_read_growth_per_doubling`, which measured 2.33x per doubling on a loaded machine. It does not use the daemon. The whole performance suite then passed alone, 49 of 49.
