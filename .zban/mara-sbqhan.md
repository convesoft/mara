---
title: mara:test:performance stops at the first failing test
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:35Z
---

When one performance test fails, the target ends and the other results are missing. After a slowdown a contributor has to run the suite again by hand to see what else is affected, and a run takes about a minute alone on the machine.

`pnpm nx run mara:test:performance --skip-nx-cache` shows it when any test fails.

Cause: nx-rust adds `--no-fail-fast` only when a run covers several crates (`node_modules/@convesoft/nx-rust/src/executors/command.js:202`), and it has no option for it. nextest reads `fail-fast = false` from a profile in `.config/nextest.toml`. That would need no change of nx-rust, but it was not tried.

See ADR-NX-RUST-TASKS in [decisions](../docs/decisions.mara.md).

Checked: read at `ac3da879` with the installed nx-rust.

- [ ] A run with two failing performance tests reports both, and its JUnit report holds every test
- [ ] The run still fails
