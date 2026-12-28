---
title: Run the hosts suite against another Node addon and browser module
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-nagerc
created_at: 2026-12-28T14:04:44Z
closed_at: 2026-12-28T14:23:08Z
---

**Outcome.** The suite `hosts` can test a Node addon and a browser module that another toolchain built, as `MARA_BIN` lets the other suites test another executable.

The addon and the browser module move to Blood after the executable (ADR-PORT-HOSTS). `crates/mara/tests/hosts/node.rs` always takes both from this build, so today only `dev benchmark addon` and `dev benchmark browser` compare another build, on a few operations.

- [x] The suite takes the path of another addon, with its `mara` and `souffle` beside it.
- [x] The suite takes the path of another `mara.wasm`.
- [x] Without them it tests this build, as now.

## Summary of Changes

`MARA_NODE_ADDON` and `MARA_BROWSER_MODULE` name other builds for the suite `hosts`, and `MARA_BIN` now names its executable too. The suite puts that executable and the pinned Soufflé beside the addon.

Proof, on 2026-12-28, with `cargo nextest run --locked --package mara --test hosts`:

- This build: 10 of 10 pass. Debug builds of another checkout, given by path: 10 of 10.
- The published 0.4.1-rc.5: 9 of 10. `library_daemon` needs the test hooks, which a release build lacks.
- The addon of 0.4.0: 3 fail. The module of 0.4.0: 4 fail. So the suite tests the named files.
- A path that names no file: all fail with the name of the variable.
- `dev evidence` with all three variables naming files that do not exist: exit 0, so it ignores them. Before that fix, results of another addon or module counted for this checkout.
- `dev checks`: exit 0.

Ruled out: taking `mara` from the folder of the addon. The suite compares with the CLI in any case, so one variable names the executable for both.
