---
title: Run mara's commands through dev with set-up-project-commands
status: done
type: task
created_at: 2026-12-27T09:44:42Z
closed_at: 2026-12-27T10:02:25Z
---

`dev` runs the commands that a repository declares in its root `dev.toml`. This issue is the adoption with the skill `/set-up-project-commands`.

Goal: `dev` runs every local command of this repository with the same results as today. The scripts and Nx targets stay, and `dev` calls them. CI keeps its direct commands, because `dev` is not installed there.

- [x] `dev.toml` declares setup, build, test, check and checks, with the affected, evidence, assumptions and performance forms.
- [x] `t3.json` holds only the worktree hook, which runs `dev setup`.
- [x] AGENTS.md and the documents name the `dev` commands.
- [x] Each `dev` command gives the exit status, output and test counts of its direct command, for a pass and for a failure.

## Summary of Changes

`dev.toml` declares the local commands and calls the existing scripts and Nx targets. `t3.json` holds only the worktree hook, which runs `dev setup`. AGENTS.md and the documents name the `dev` commands. ADR-DEV-COMMANDS records the decision.

Proof, with `dev` 0.2.1 at a9d71c08 on omahawk. Each command ran once directly and once through `dev`:

- The passing runs of build, test, evidence, check, assumptions, checks and affected used `--skip-nx-cache`, or skip the cache themselves. Both forms exit 0.
- `dev test`, evidence and checks run 1,107 nextest and 279 Vitest cases in both forms. The evidence views have the same rows.
- `dev test --affected --base <commit>` and `pnpm run test:affected --base=<commit>` select the same 102 tests for a one-line edit of `crates/mara/src/cli/guide.rs`.
- `dev checks --variant performance` and `pnpm run checks` both pass the 49 performance tests, which Nx never caches. Their functional suites partly came from the cache.
- With a deliberate failure, every form exits 1 and reports the same failed tasks.
- `dev setup` and the old hook gave two fresh worktrees the same files in `target/`. Both exit 1 when the lockfile is stale.
- `berth status` showed one entry for each command, so nothing takes two slots.

Ruled out: `needs` for `dev checks`, which would start three Nx runs with a slot each, and a setup script, because the steps need no shell.

No check of this repository uses an older Mara release. CI and `mara:validate` build Mara from the checkout.
