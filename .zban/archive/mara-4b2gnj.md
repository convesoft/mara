---
title: Hold the repeated test code of mara-in-process once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:24:36Z
closed_at: 2026-12-25T18:37:17Z
---

The library tests in `crates/mara-in-process/tests/library` hold each repeated piece of test code once and test exactly what they test today.

An audit found five duplicates in `inputs.rs`, `write.rs` and `project.rs`. No production code, assertion or Mara item changes.

- [x] Share the temporary project fixture of `inputs.rs` and `write.rs` (small-crates-01/f1, clones-01/f11)
- [x] Create the FIFOs of the `.gitignore` test through one helper (small-crates-01/f7)
- [x] Collect the path and code of each diagnostic through one helper (clones-04/f3)
- [x] Let `tempfile` create and remove the directories of `project.rs` (small-crates-02/f1)
- [x] Show that the same tests run and that no test, check or marker is lost

## Summary of Changes

`fixture.rs` holds the one temporary directory of the library tests, with its canonical root and its `path` and `write` methods. `inputs.rs`, `write.rs` and `project.rs` use it and keep their own prefix, configuration, schema and special methods. In `inputs.rs`, `paths_and_codes` and a local `mkfifo` closure each replace two equal blocks. No assertion changed.

The copies in `inputs.rs` and `write.rs` were equal except for the prefix and the constants, which are now arguments. The copy in `project.rs` made its directory by hand. The `tempfile` side won, with these differences:

- The random part of the directory name comes from `tempfile`, no longer from the process ID, the clock and a counter.
- On Unix the directory has mode 0700, no longer the mode that the umask gives.
- An existing directory of the same name is never reused.

Proof at b34a1e14, against the base 2d7e5df8:

- `pnpm run checks:fast` passed. The same 51 `mara-in-process` tests ran before and after, by name.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,263 tests on both sides. No `@mara` marker was lost or moved.
- Outside `.zban/` the change removes 33 lines net.

Ruled out: `tests/write_pauses.rs` keeps its own fixture. It is another test binary, and no finding names it.
