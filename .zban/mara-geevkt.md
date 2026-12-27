---
title: Run mara's commands through dev with set-up-project-commands
status: in-progress
type: task
created_at: 2026-12-27T09:44:42Z
---

`dev` runs the commands that a repository declares in its root `dev.toml`. This issue is the adoption with the skill `/set-up-project-commands`.

Goal: `dev` runs every local command of this repository with the same results as today. The scripts and Nx targets stay, and `dev` calls them. CI keeps its direct commands, because `dev` is not installed there.

- [ ] `dev.toml` declares setup, build, test, check and checks, with the affected, evidence, assumptions and performance forms.
- [ ] `t3.json` holds only the worktree hook, which runs `dev setup`.
- [ ] AGENTS.md and the documents name the `dev` commands.
- [ ] Each `dev` command gives the exit status, output and test counts of its direct command, for a pass and for a failure.
