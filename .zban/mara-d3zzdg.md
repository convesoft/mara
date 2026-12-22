---
title: Count connections correctly when the test server sees a reused port
status: in-progress
type: bug
priority: low
discovered_from: mara-3bpffp
created_at: 2026-12-22T20:12:52Z
---

`no_other_operation_connects_to_another_machine` failed once in a local performance run with 18446744073709551615 connections instead of 0. The same code passed the runs before and 25 repetitions after.

`GrammarServer::connections` in `crates/mara/tests/support/grammar_server.rs` connects once more and waits until `accepted` holds its local address. When the system gives this connection the port of an earlier one, the address is already there. The function then counts a connection that the server has not accepted yet and subtracts one too many. This follows from the code. The reuse itself was not observed.

- [ ] Wait for the new connection itself, for example until the address occurs once more than before
- [ ] Repeat a call with a reused port in a test
