---
title: Keep the reused-port test of the grammar server from losing its port
status: done
type: bug
priority: low
related:
  - mara-xe7yz8
discovered_from: mara-sbf41e
created_at: 2026-12-23T07:27:55Z
closed_at: 2026-12-23T21:12:20Z
---

`the_server_counts_every_connection_before_one_from_a_reused_port` in `crates/mara/tests/code/add.rs` failed once in a full `pnpm run checks` with `AddrInUse` from its `bind`, then passed 20 runs alone and the next full run. The test closes a connection and binds its local port again. Probable cause, not confirmed: a test that ran in parallel took the port in between.

- [x] The test cannot fail because another process holds the port

It failed again on 2026-12-23 in a full `pnpm run checks` for mara-48e3xe, with the same `AddrInUse` from `bind`, and then passed 30 runs alone.

## Merged from mara-xe7yz8

mara-xe7yz8 reported the same failure and is cancelled as a duplicate of this issue. It was discovered from mara-fz321j.

- Evidence: `add::the_server_counts_every_connection_before_one_from_a_reused_port` failed once with `AddrInUse` at `reused.bind` in a full `pnpm run checks`, and passed alone.
- Diagnosis there: the test binds the ephemeral port of a closed connection again, which another test running at the time can hold.
- Proposed fix there: retry with a new connection when the port is taken.

## Summary of Changes

The recorded cause was mostly wrong. No other process has to hold the port. `connect` can choose a port on which a closed connection to another address is still in TIME_WAIT, and `bind` refuses that port until the entry expires. In all 74 failures examined, the only sockets on the port were in TIME_WAIT, and a second `bind` failed as well.

The test now lets `bind` choose the port. The first and the reusing socket both hold it, with `SO_REUSEADDR`, before either connects, so it is never released. The first connection closes with a reset, because otherwise its closing socket can make the second `connect` fail with `AddrNotAvailable`. The test also checks that another socket cannot bind the port after the first connection closed, and that the second connection uses it. All three connection-count assertions are unchanged.

Evidence, from running the real test binary in a private network namespace with 2000 ephemeral ports:

| Test | No other process | Two processes taking and releasing ports |
| --- | --- | --- |
| Before | 68 of 300 failed, `AddrInUse` at `bind` | 290 of 600 failed, `AddrInUse` at `bind` |
| Port held, normal close | 0 of 300 failed | 157 of 600 failed, `AddrNotAvailable` at `connect` |
| Port held, reset on close | 0 of 300 failed | 0 of 600 failed |

Outside the namespace the old test failed 10 of 400 runs. With the port-based count that mara-d3zzdg replaced put back, the new test fails with 0 instead of 1, so it still covers that defect.

## Decisions made

- Hold the port instead of the retry proposed in mara-xe7yz8. Binding the same port again fails until TIME_WAIT expires, and a retry with a new connection would only make the failure rarer.
