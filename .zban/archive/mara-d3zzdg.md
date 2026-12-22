---
title: Count connections correctly when the test server sees a reused port
status: done
type: bug
priority: low
discovered_from: mara-3bpffp
created_at: 2026-12-22T20:12:52Z
closed_at: 2026-12-22T20:38:05Z
---

`no_other_operation_connects_to_another_machine` failed once in a local performance run with 18446744073709551615 connections instead of 0. The same code passed the runs before and 25 repetitions after.

`GrammarServer::connections` in `crates/mara/tests/support/grammar_server.rs` connects once more and waits until `accepted` holds its local address. When the system gives this connection the port of an earlier one, the address is already there. The function then counts a connection that the server has not accepted yet and subtracts one too many. This follows from the code. The reuse itself was not observed.

- [x] Wait for the new connection itself, for example until the address occurs once more than before
- [x] Repeat a call with a reused port in a test

## Summary of Changes

- `GrammarServer::connections` sends a request on its own connection and waits for the answer. The server accepts and answers in order, so all earlier connections are then counted, whatever ports they had.
- `the_server_counts_every_connection_before_one_from_a_reused_port` binds a connection to the port of an earlier one while the server is busy. With the old wait, and its earlier port released, the count was 0 instead of 1. With the fix it is 1.
- The workspace version is `0.4.1-rc.1` for mara-cbnenv, and README no longer describes `0.4.0-rc.2` as the prerelease.
- `pnpm run checks` passed: 684 functional and 45 performance tests.

## Decisions made

- `socket2`, already in `Cargo.lock`, is a direct test dependency, because the standard library cannot connect from a chosen port.
