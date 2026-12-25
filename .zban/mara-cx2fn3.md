---
title: A daemon query can run another entry when the configuration changes during the request
status: todo
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T15:41:52Z
---

A query through the daemon can return the rows of a different query, or fail with `daemon-lost`, when the entries of `.mara/config.toml` are reordered while the request starts. The window is well under a millisecond, another request or the background derivation must load the new configuration within it, and the next request is right again. Direct mode is not affected.

There is no command that shows it reliably. The path through the code at `11355cbd`:

1. `prepare` in `crates/mara/src/cli/query.rs:206` opens project A and releases the lock of the session's inputs. Line 213 takes the index of the entry in A, and line 220 checks its kind in A.
2. `inputs.generation` at `crates/mara/src/cli/query.rs:243` takes the lock again (`crates/mara/src/inputs.rs:634-637`). If another request or `mara-derive` loaded the project in between, `project_for` (`crates/mara/src/inputs.rs:303-313`) reads the configuration again and gives project B.
3. The request keeps the index from A (`crates/mara/src/cli/query.rs:250-255`). `Request::entry` (`:191-193`) and `rules::consume` (`crates/mara/src/rules/consumer.rs:96-116`) use it on the entries of B.

The result is the outcome of another entry. An index out of range, or an entry of another kind (`unreachable!` at `crates/mara/src/cli/query.rs:361`), panics, and the client sees `daemon-lost`.

See REQ-NEVER-STALE in [the daemon](../docs/daemon.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Traced through the code by the audit's second check, not reproduced. The files named are unchanged on `main` at `dd96849d`.

- [ ] A request resolves the name of its entry in the configuration that it evaluates
- [ ] A test changes the order of the entries between the two steps, at a controlled point and not by timing
