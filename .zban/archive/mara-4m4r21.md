---
title: Say in AGENTS.md how to run dev doctor
status: done
type: task
discovered_from: mara-f4cgt2
created_at: 2026-12-28T14:50:06Z
closed_at: 2026-12-28T14:50:09Z
---

**Outcome.** AGENTS.md says how to run `dev doctor`, so its failure is not taken for a broken setup.

`dev doctor` stops with "packages/mara-npm: cannot find the program dev-npm" after a complete `dev setup`, because that program is only in `node_modules/.bin`. The maintainer approved the line.

- [x] AGENTS.md names the `PATH` that `dev doctor` needs, and `emcc`.

## Summary of Changes

Added one line to AGENTS.md. In a fresh worktree after `dev setup`, plain `dev doctor` misses `dev-npm` and `emcc`. With `node_modules/.bin` on `PATH` it misses only `emcc`, which this machine does not have. `dev checks` passes.

Ruled out: removing `dev-npm` from the programs that `dev doctor` checks. The release tasks need it.
