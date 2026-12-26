---
title: A failing test of the code or relink suite can leave an unreadable file or a running mara behind
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:34Z
---

Two tests clean up only when they pass:

- `Project::while_unreadable` (`crates/mara/tests/code/main.rs:209-219`) takes all rights from a file or directory, runs a closure and gives them back. If the closure panics, the mode stays 000. A directory in that state can also keep the temporary project from being removed.
- `a_rename_waits_for_the_lock_and_applies_to_the_changed_file` (`crates/mara/tests/relink/safety.rs:239-265`) starts `mara` and then compares the files. If a comparison fails, the test ends before it waits for the process.

There is no command that shows it without a failing assertion. To see the first, add `panic!()` to a closure given to `while_unreadable`.

`MadeWritable` in `crates/mara/tests/fix.rs` shows a guard that gives a mode back when it is dropped.

Checked: read at `ac3da879`, not reproduced. The second test verifies REQ-WRITERS-SERIALIZED in [writes.mara.md](../docs/authoring/writes.mara.md) and keeps its marker.

- [ ] The mode is given back when the closure panics
- [ ] The child process is ended and waited for when an assertion fails
