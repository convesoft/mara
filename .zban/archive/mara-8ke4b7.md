---
title: Halve the debug builds of each worktree with line tables only
status: done
type: task
created_at: 2026-12-25T11:50:06Z
closed_at: 2026-12-25T11:52:53Z
---

Goal: a debug build in a worktree takes about half the disk and clearly less CPU, and a panic or backtrace still names its file and line.

Context: asked for by the maintainer on 2026-12-25 in an audit of compute use. Every worktree builds its own `target/debug` (9 to 13 GB in worktrees after a day of work, 26 GB in the main checkout). CI already builds without debug information.

- [x] Build with `debug = "line-tables-only"` in the dev profile, measured against the full debug information
- [x] A panic's backtrace names the file and line

## Summary of Changes

`[profile.dev] debug = "line-tables-only"` in the workspace manifest.

Measured on 2026-12-25 with `cargo nextest run --workspace --no-run` from an empty target directory, one build each, 8 jobs:

- `target/debug`: 7.9 GB before, 3.7 GB after. The `mara` binary: 365 MB before, 152 MB after.
- CPU time: 300 s before, 184 s after. Wall time: 54 s before, 34 s after. The second build ran beside another one, which can only have slowed it down.

`addr2line` resolves functions of the new `mara` to file and line, and a panic of a program built with this profile prints a backtrace with both. `pnpm run checks:fast` passed.

Ruled out: no debug information at all, as in CI. A backtrace then has no lines, and agents work from those.
