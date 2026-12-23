---
title: Chains of 1,000 joins in browser_limits reach the 10 s time limit on a busy machine
status: todo
type: bug
discovered_from: mara-0ynmp5
created_at: 2026-12-23T13:51:11Z
---

Two of three full runs of `mara:test` on 9e6a8cf failed only in `mara::hosts browser_limits`. Both ran in a shared Berth slot on a 4-core machine. The third had the machine to itself and passed.

- "a disconnected chain of joins returns the CLI rows in one run and keeps the edits" failed both times. The native CLI answered `program-fault`: "the evaluation was stopped at its time limit of 10 s".
- "a thousand numeric joins produce both validation diagnostics and keep the edit" failed once as well.

A native evaluation of 1,000 joins of the same shape took 3.0 to 3.2 s at a load average of 7, on two branches. The limit counts wall time, and neither test is about it.

`declare` in `crates/mara/tests/hosts/node/support/programs.ts` already takes a `timeLimit`.

- [ ] Give the tests of long join chains a time limit that a busy machine keeps, and leave the default for the tests of the limit itself.
