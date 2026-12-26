---
title: Report the watcher and pause failures that Mara reads as nothing to do
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:06:43Z
closed_at: 2026-12-26T08:47:25Z
---

Goal: Mara reports a watcher whose `poll` fails and a pause marker it cannot inspect, where it reads each of these as nothing to do.

Findings of the slop audit, unit `fix:mara-src-inputs`:

- [x] `mara-src-15/f1`: `pause` in `crates/mara/src/hooks.rs` returns success on every metadata error of its marker.
- [x] `mara-src-23/f5`: `Inner::run` in `crates/mara/src/watch.rs` ignores the result of `poll`.

The third finding of the unit, `mara-src-22/f10`, a directory entry whose type cannot be determined, waits for the maintainer in mara-vh5nxn.

## Summary of Changes

The ground of both fixes is page text and no Mara item, so their tests carry no marker.

- `poll`: a failure other than `EINTR` joins the watcher's recovery, a rescan of every session and a wait of 100 ms. Page: `docs/daemon.mara.md`, "A watcher overflow or error triggers a full rescan: every session re-derives, which checks every input." Test: `a_failing_poll_rescans_every_session_and_does_not_spin`, which sets the daemon's soft limit of open files to 0. On `main` the watcher thread used 960 ms of CPU time in 1 s and never rescanned.
- Pause marker, debug builds only: a failure other than `NotFound` refuses the write with `io-error`. Page: `docs/authoring/writes.mara.md`, "a failed read or write gives `io-error`". Test: `a_pause_marker_that_cannot_be_examined_refuses_the_edit`.

Proof: `pnpm run checks:fast` passes with 785 cases of the `mara` crate against 783 before. `verification-changes` and `test-changes` report no loss. The new watcher test passed 30 times in a row and the `daemon` suite 10 times. A signal to the idle watcher thread caused no derivation.

Ruled out:

- Waiting once for the rescan in the watcher's test: a limit restored between the watcher's last derivation and its next `poll` leaves nothing to derive, so such a run is repeated with a new daemon.

Known gap: no test overflows the watcher's event queue.
