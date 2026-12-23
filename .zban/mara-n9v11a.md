---
title: Keep the reused-port test of the grammar server from losing its port
status: in-progress
type: bug
priority: low
related:
  - mara-xe7yz8
discovered_from: mara-sbf41e
created_at: 2026-12-23T07:27:55Z
---

`the_server_counts_every_connection_before_one_from_a_reused_port` in `crates/mara/tests/code/add.rs` failed once in a full `pnpm run checks` with `AddrInUse` from its `bind`, then passed 20 runs alone and the next full run. The test closes a connection and binds its local port again. Probable cause, not confirmed: a test that ran in parallel took the port in between.

- [ ] The test cannot fail because another process holds the port

It failed again on 2026-12-23 in a full `pnpm run checks` for mara-48e3xe, with the same `AddrInUse` from `bind`, and then passed 30 runs alone.

## Merged from mara-xe7yz8

mara-xe7yz8 reported the same failure and is cancelled as a duplicate of this issue. It was discovered from mara-fz321j.

- Evidence: `add::the_server_counts_every_connection_before_one_from_a_reused_port` failed once with `AddrInUse` at `reused.bind` in a full `pnpm run checks`, and passed alone.
- Diagnosis there: the test binds the ephemeral port of a closed connection again, which another test running at the time can hold.
- Proposed fix there: retry with a new connection when the port is taken.
