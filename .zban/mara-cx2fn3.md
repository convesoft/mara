---
title: A daemon query can run another entry when the configuration changes during the request
status: todo
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T15:41:52Z
---

A query through the daemon can return the rows of a different query, or fail with `daemon-lost`, when an entry is added to, removed from or renamed in `.mara/config.toml` while the request starts. The change must shift the position of the requested entry, as a new `views.aaa` does for every view after it. Swapping two tables in the file does nothing, because Mara reads the entries by kind and then by name (`crates/mara-engine/src/config/rules.rs:158-163`). The window is well under a millisecond, another request or the background derivation must load the new configuration within it, and the next request is right again. Direct mode is not affected.

There is no command that shows it reliably. The path through the code at `11355cbd`:

1. `prepare` in `crates/mara/src/cli/query.rs:206` opens project A and releases the lock of the session's inputs. Line 213 takes the index of the entry in A, and line 220 checks its kind in A.
2. `inputs.generation` at `crates/mara/src/cli/query.rs:243` takes the lock again (`crates/mara/src/inputs.rs:634-637`). If another request or `mara-derive` loaded the project in between, `project_for` (`crates/mara/src/inputs.rs:303-313`) reads the configuration again and gives project B.
3. The request keeps the index from A (`crates/mara/src/cli/query.rs:250-255`). `Request::entry` (`:191-193`) and `rules::consume` (`crates/mara/src/rules/consumer.rs:96-116`) use it on the entries of B.

The result is the outcome of another entry. It can be of another kind: a query and a view both read rows, so a query can return the rows of a view without an error. When the index is out of range, or a query or view gets the index of an invariant or a gate (`unreachable!` at `crates/mara/src/cli/query.rs:361`), the request panics and the client sees `daemon-lost`.

See REQ-NEVER-STALE in [the daemon](../docs/daemon.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Traced through the code by the audit's second check, not reproduced. The files named are unchanged on `main` at `dd96849d`.

- [ ] A request resolves the name of its entry in the configuration that it evaluates
- [ ] A test adds or removes an entry that shifts the index of the requested one between the two steps, at a controlled point and not by timing
