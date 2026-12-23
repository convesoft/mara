---
title: Keep the reused-port test from failing when another process takes the port
status: todo
type: bug
priority: low
discovered_from: mara-fz321j
created_at: 2026-12-23T11:29:56Z
---

`add::the_server_counts_every_connection_before_one_from_a_reused_port` in `crates/mara/tests/code/add.rs` failed once with `AddrInUse` at `reused.bind` in a full `pnpm run checks`, and passed alone. The test binds the ephemeral port of a closed connection again, which another test running at the time can hold.

- [ ] Retry with a new connection when the port is taken.
