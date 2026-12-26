---
title: Report what mara and its init tests hide when a read or a line number fails
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-26T08:00:52Z
---

One outcome: `mara get` names the line that the caller asked for when the number is too large to hold, and the `init` suite reports a file or link that it cannot read. The slop audit found five places where a failure is hidden. This issue decides each of them.

- [ ] `tree` in `crates/mara/tests/init.rs` records a symbolic link by its target and fails on a file it cannot read (`mara-tests-19/f8`).
- [ ] The pause loop of the `init` suite retries only while `paused` does not exist (`mara-tests-19/f13`).
- [ ] `get` of a code line past `usize::MAX` names that line in its error (`mara-src-07/f13`).
- [ ] `print` in `crates/mara/src/cli.rs` ignores every failed write (`mara-src-01/f7`): decide whether an accepted item covers the fix.
- [ ] `root` in `crates/mara/src/cli/init.rs` calls a path whose metadata it cannot read "not a directory" (`mara-src-06/f4`): decide whether an accepted item covers the fix.

`mara get` prints the largest number that the host's `usize` holds: 18446744073709551615 natively and 4294967295 in the browser. REQ-SAME-RESULT-ON-EVERY-HOST says: "Given the same file contents, every host returns the same result for an operation it supports."
