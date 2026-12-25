---
title: Keep the worktree setup script in t3.json
status: done
type: task
created_at: 2026-12-25T07:38:21Z
closed_at: 2026-12-25T07:40:24Z
---

## Goal

The command that prepares a new worktree is under review in `t3.json`, so that every machine sets a worktree up the same way.

## Context

- The setup ran only from T3 Code's settings on one machine: install dependencies, copy Soufflé and its WebAssembly module, copy the coverage baseline from the main checkout.
- T3 Code's `t3.json` accepts a script with `runOnWorktreeCreate` and `async` (schema in `packages/contracts/src/t3ProjectFile.ts` of `pingdotgg/t3code`).
- T3 Code does not run a script straight from `t3.json`. Its settings offer "Import from t3.json", and the imported copy runs. So each machine imports the script once. T3 Code offers no import for a script whose name or command a saved one already has, so after a change the saved script is edited, or deleted and imported again.
- `t3.json` has no key for MCP servers. An override of the Mara server stays in T3 Code's project settings.

## Tasks

- [x] Add the setup script to `t3.json`
- [x] Say in the distribution page where the setup is defined and that T3 Code needs it imported
- [x] Bring this machine's saved script in line with the file

Implements no Mara item: it changes no behaviour of Mara.

## Summary of Changes

- `t3.json` gained the script `Set up a worktree`, which runs when a worktree is created and holds the agent until it ends. It installs the dependencies, copies Soufflé and its WebAssembly module, and copies the coverage baseline.
- The distribution page says where the setup is defined and that T3 Code runs it only after an import in the project's settings.
- The saved script of the T3 project on the maintainer's machine now has the same name and command. The earlier guard for a missing `scripts/copy-coverage-baseline.sh` is gone, because `main` has the script.

Checks: `pnpm run checks:fast` exit 0, `zban check`. Not checked: that a new worktree runs the script. The review confirmed from T3 Code's source that a saved script of the same name hides the import.
