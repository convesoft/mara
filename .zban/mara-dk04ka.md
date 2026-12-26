---
title: A test name after -- makes mara:test run every suite
status: todo
type: task
priority: low
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

`pnpm nx run mara:test --test <suite>`, as `AGENTS.md:13` documents it, runs one suite. With `-- <name>` behind it the task runs every suite of `mara`: neither the suite nor the name has an effect, and the task passes. It prints a warning about the name and none about `--test`. `AGENTS.md` does not say how to run one test.

Checked: reproduced at `40e41cec` in a scratch clone. `--test facts` ran 5 tests. `--test facts --skip-nx-cache --output-style=static -- a_name_that_no_test_has` ran 800 tests and exited 0. The guide of `@convesoft/nx-rust` says that only its `run` target forwards arguments after `--`.

- [ ] `AGENTS.md` names a command that runs one test of a suite, and says that `mara:test` takes nothing after `--`
