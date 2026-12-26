---
title: A missing file of Soufflé's messages counts as empty
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:35Z
---

Mara creates the files for Soufflé's output before it starts Soufflé. If one is gone afterwards, something removed it, and a fault that it held is lost. Mara reads it as empty and goes on, so the answer can look complete.

There is no command that shows it. At `ac3da879`, `bounded_read` (`crates/mara/src/rules.rs:334-344`) gives no bytes for a file that is not found, but returns every other error.

One case is legitimate: with a console, in provenance mode, Mara reads the replies from a pipe and creates no file for the standard output.

See REQ-UNAVAILABLE-NOT-PARTIAL in [engine](../docs/engine.mara.md).

Checked: read at `ac3da879`, not reproduced. It needs another process that deletes from Mara's private directory during a run.

- [ ] A missing file that Mara created is a fault, as an unreadable one is
- [ ] A test covers it, and provenance mode works as before
