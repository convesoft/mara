---
title: Share a local coverage baseline across worktrees for affected tests
status: in-progress
type: task
discovered_from: mara-kf2tkp
created_at: 2026-12-24T10:21:39Z
---

Goal: `pnpm nx affected -t test` selects tests in any worktree, so `test:affected` can be registered in `t3.json`.

Context: nx-rust selects against `target/affected/` (`cargo-affected`, `coverage.db`, `nx-rust-context.json`), which `nx run cargo-workspace:coverage-baseline` collects. A worktree has none, so every local run takes the full suite. The plugin already runs all tests of crates that depend on a changed binary crate, so the CLI integration tests stay covered.

- [ ] Find out whether a baseline collected in one checkout is accepted in a worktree at another path; if not, record why
- [ ] Collect the baseline in the main checkout and give it to new worktrees, for example in the T3 worktree setup script
- [ ] Refresh it when `main` advances, without blocking foreground work
- [ ] Register `test:affected` with `/set-up-project-commands` and record its measured run in AGENTS.md
