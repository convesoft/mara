---
title: Remove the copies that clippy::redundant_clone does not report
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:37:53Z
closed_at: 2026-12-25T19:53:41Z
---

The needless copies that `clippy::redundant_clone` cannot see, and two leftovers of the mechanical sweeps, are gone, and nothing behaves differently.

A full audit found ten places. The lint, turned on in mara-4b1qbx, reports only a clone whose value is dropped unused. It does not report a copy that is made only to be borrowed, or a clone in a loop or a closure.

- [x] Remove the remaining copies in the engine tests, `mara daemon start`, the schema conversion and the `mara` tests.
- [x] Replace the one `Daemons::kill_once` call with a drop and delete the method.
- [x] Ask Soufflé's worker for exactly the replies that provenance mode reads, without one discarded byte, and keep a count past 32 bits an overflow (REQ-EXPLAIN-OUTCOMES, REQ-BROWSER-LOCAL-WORKSPACE).
- [x] Show that the same tests run and that no Mara marker is lost.

## Summary of Changes

- Engine tests: `applied` lends the snapshot's file to `ReadBack::edit`, which keeps no reference. The last row's text borrows `contents`, which nothing changes.
- `mara daemon start` copies the umask alone. The cloned temporary directory was replaced at once.
- The schema conversion moves each source type into the relation. Nothing reads the list after the loop.
- `mara` tests: the expectations in `writes.rs` borrow the document that outlives them. `add.rs` moves a query and two URLs at their last use and compares bytes with bytes. `edits.rs` lends the bytes it keeps and compares by reference.
- `Daemons::kill_once` is gone. Its body was `drop(self)`, so `drop(self.daemons)` runs the same `Drop`. A test that panics never reached that body differently, because unwinding drops `Daemons` through the same `Drop`.
- Provenance mode asks the worker for 16 MiB of replies, not one byte more. `replay` already cut that byte off and finds an overflow by `stdout_length`, which counts everything printed. A count past 32 bits used to fall back to the length of the kept bytes, which found the overflow only because of the extra byte. It now becomes the largest `usize`. The standard error count shares that conversion and is only used as an upper bound, so its result stays the same.

Proof:

- `pnpm run checks:fast`, `pnpm nx run mara-engine:build:wasm32`, `pnpm nx run mara-wasm:lint:wasm32` and `pnpm nx run mara:test:performance` exit 0.
- The same 1,066 nextest cases by name and 248 Vitest cases pass before and after, and 49 performance tests pass.
- `verification-changes` and `test-changes` return only `complete`. No marker is lost or moved.
- No test prints more than 4 GiB of replies. The 32-bit case was checked by reading.

Ruled out: removing the cut in `replay`, because the bytes come from outside the module.

`mara-tests-12/f10` of the audit had nothing left: main compares `json["started"]` by reference.
