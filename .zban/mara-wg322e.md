---
title: Mara leaves its private evaluation directories behind under a umask that takes the owner's read right
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:34Z
---

With a umask such as 0400, each evaluation leaves a directory `mara-evaluation-*` in the temporary directory. It holds the project's facts as text, and nothing says that it stayed.

In a Mara project:

```sh
mkdir "$HOME/umask-test"
(umask 0400; TMPDIR="$HOME/umask-test" mara --no-daemon project validate)
ls -l "$HOME/umask-test"
chmod -R u+rwx "$HOME/umask-test"
```

The validation reports a `program-fault` diagnostic, `cannot read what Soufflé printed: Permission denied (os error 13)`, and four directories with the mode `d-wx------` stay.

Cause: `tempdir` in `crates/mara/src/caller.rs:226-236` applies the umask to the mode 0700. Removing the directory needs to list it, and that fails. `TempDir` ignores the error when it is dropped.

See REQ-PROGRAM-FAULTS-REPORTED in [evaluation](../docs/rules/evaluation.mara.md).

Checked: reproduced at `9c3a8261`. The product code is the same at `ac3da879`.

- [ ] A run under this umask leaves nothing in the temporary directory. A private directory that always has the mode 0700 would do it, and would let the evaluation work
- [ ] A test covers it. `crates/mara/tests/programs/faults.rs` now makes the directories listable itself, and that step goes
