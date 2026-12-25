---
title: Remove the copies that clippy::redundant_clone does not report
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:37:53Z
---

The needless copies that `clippy::redundant_clone` cannot see, and two leftovers of the mechanical sweeps, are gone, and nothing behaves differently.

A full audit found ten places. The lint, turned on in mara-4b1qbx, reports only a clone whose value is dropped unused. It does not report a copy that is made only to be borrowed, or a clone in a loop or a closure.

- [ ] Remove the remaining copies in the engine tests, `mara daemon start`, the schema conversion and the `mara` tests.
- [ ] Replace the one `Daemons::kill_once` call with a drop and delete the method.
- [ ] Ask Soufflé's worker for exactly the replies that provenance mode reads, without one discarded byte, and keep a count past 32 bits an overflow (REQ-EXPLAIN-OUTCOMES, REQ-BROWSER-LOCAL-WORKSPACE).
- [ ] Show that the same tests run and that no Mara marker is lost.
