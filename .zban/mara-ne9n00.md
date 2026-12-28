---
title: Run the hosts suite against another Node addon and browser module
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-nagerc
created_at: 2026-12-28T14:04:44Z
---

**Outcome.** The suite `hosts` can test a Node addon and a browser module that another toolchain built, as `MARA_BIN` lets the other suites test another executable.

The addon and the browser module move to Blood after the executable (ADR-PORT-HOSTS). `crates/mara/tests/hosts/node.rs` always takes both from this build, so today only `dev benchmark addon` and `dev benchmark browser` compare another build, on a few operations.

- [ ] The suite takes the path of another addon, with its `mara` and `souffle` beside it.
- [ ] The suite takes the path of another `mara.wasm`.
- [ ] Without them it tests this build, as now.
