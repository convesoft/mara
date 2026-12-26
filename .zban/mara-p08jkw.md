---
title: A write through the daemon can leave an unnamed temporary file when the file system refuses a mode change
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:30Z
---

When a command creates a new document through the daemon and the file system refuses to change a file's mode, the command fails and a hidden file `.mara-tmp-<process>-<n>` stays beside the document. The error does not name it. Mara promises that a refused edit changes nothing.

There is no command that shows it on an ordinary file system. The path through the code at `ac3da879`:

1. `temporary_file` (`crates/mara/src/write.rs:467-485`) asks for the file with `create_new` (`crates/mara/src/caller.rs:185-198`).
2. `create_new` creates the file, then calls `file.set_permissions(..)?`. It does so only for a client's umask, which only the daemon has.
3. If that call fails, `temporary_file` returns the error. The path is lost, so nobody removes the file or names it.

`create_dir` and `tempdir` in `caller.rs` also create first and change the mode second. A failed change leaves the directory of `create_dir` behind. `tempdir` removes its own when the value is dropped.

See REQ-REFUSED-EDIT-CHANGES-NOTHING in [writes](../docs/authoring/writes.mara.md).

Checked: read in the code at `ac3da879`, not reproduced. It needs a file system that refuses `fchmod`, such as some network or FAT mounts.

- [ ] A failed mode change removes the file or directory just created, and the error names it if that fails too
- [ ] A test at the boundary of the mode change covers a new document through the daemon
