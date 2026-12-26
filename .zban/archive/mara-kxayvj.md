---
title: Report the entry, watcher and pause failures that Mara reads as nothing to do
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:06:43Z
closed_at: 2026-12-26T08:47:25Z
---

Goal: Mara reports a directory entry it cannot classify, a watcher whose `poll` fails and a pause marker it cannot inspect, where it reads each of these as nothing to do.

Findings of the slop audit, unit `fix:mara-src-inputs`:

- [x] `mara-src-15/f1`: `pause` in `crates/mara/src/hooks.rs` returns success on every metadata error of its marker.
- [x] `mara-src-22/f10`: `list` in `crates/mara/src/tracked.rs` gives an entry of unknown type the kind of a socket, and the walk in `crates/mara/src/inputs.rs` skips it without a diagnostic.
- [x] `mara-src-23/f5`: `Inner::run` in `crates/mara/src/watch.rs` ignores the result of `poll`.

A project that validated before validates the same.

## Summary of Changes

The ground of all three fixes is page text and no Mara item, so their tests carry no marker.

- `poll`: a failure other than `EINTR` joins the watcher's recovery, a rescan of every session and a wait of 100 ms. Page: `docs/daemon.mara.md`, "A watcher overflow or error triggers a full rescan". Test: `a_failing_poll_rescans_every_session_and_does_not_spin`, which sets the daemon's soft limit of open files to 0. On `main` the watcher thread used 960 ms of CPU time in 1 s and never rescanned.
- Directory entry: a listing tells an entry of unknown type from a known socket, pipe or device, and each request looks it up again where an input could be. It counts as missing code where it could hold or be a code file. A failure is `io-error` at its path. Page: `docs/engine.mara.md`, "A directory that cannot be listed or examined for a `.mara`, an input that cannot be read or is not a regular file [...] are `io-error` at that path, line 1." Unit tests: `an_entry_of_unknown_type_is_an_input_or_reported` through the whole walk and `an_entry_of_unknown_type_is_looked_up_again`. A temporary switch proved the whole walk on both builds. `inputs_that_cannot_be_read_are_reported` drives the same diagnostic from an unreadable directory.
- Pause marker, debug builds only: a failure other than `NotFound` refuses the write with `io-error`. Page: `docs/authoring/writes.mara.md`, "a failed read or write gives `io-error`". Test: `a_pause_marker_that_cannot_be_examined_refuses_the_edit`.

Proof: `pnpm run checks` passes with the performance suite, 787 cases of the `mara` crate against 783 before. `verification-changes` and `test-changes` report no loss. 242 runs of `project validate` and `item list` give equal output, exit status and work counts with a build of `main` and with this one. The new watcher test passed 30 times in a row, the `daemon` suite 10 times.

Ruled out:

- Failing the whole listing on one entry of unknown type: an ignored entry would refuse a project that works.
- Looking up every socket, pipe and device again, as the first version did: the review found that a known pipe whose path is too long to examine then made a valid project invalid.
- Keeping the error in the listing: a kept listing would report a failure that is over.

Known gap: no test overflows the watcher's event queue.

The review of the first version found three defects, which are fixed: the entry's code flag, the known pipe above and a race in the watcher's test. The second review found that a document, a program or a temporary file of unknown type counted as missing code; the walk now asks one function for the role of a file in both places.
