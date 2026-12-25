---
title: Chains of 1,000 joins in browser_limits reach the 10 s time limit on a busy machine
status: done
type: bug
discovered_from: mara-0ynmp5
created_at: 2026-12-23T13:51:11Z
closed_at: 2026-12-25T12:07:45Z
---

Two of three full runs of `mara:test` on 9e6a8cf failed only in `mara::hosts browser_limits`. Both ran in a shared Berth slot on a 4-core machine. The third had the machine to itself and passed.

- "a disconnected chain of joins returns the CLI rows in one run and keeps the edits" failed both times. The native CLI answered `program-fault`: "the evaluation was stopped at its time limit of 10 s".
- "a thousand numeric joins produce both validation diagnostics and keep the edit" failed once as well.

A native evaluation of 1,000 joins of the same shape took 3.0 to 3.2 s at a load average of 7, on two branches. The limit counts wall time, and neither test is about it.

`declare` in `crates/mara/tests/hosts/node/support/programs.ts` already takes a `timeLimit`.

- [x] Give the tests of long join chains a time limit that a busy machine keeps, and leave the default for the tests of the limit itself.

## Summary of Changes

The two chain tests and the test of a thousand numeric joins in `limits.test.ts` declare a time limit of 60 s. The tests of the limit itself keep their limit of 1 s, and every other test keeps the default.

It also failed in CI on 2026-12-25, both times in `hosts-x64` with "a disconnected chain of joins": run 51775356275 on `main` and run 51781564640 of pull request #306, neither of which changed code of Mara.

`pnpm run checks:fast` passed, with `browser_limits` in 20 s. Not reproduced: the failure under load with the new limit. The next runs in CI show whether it returns.
