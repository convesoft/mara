---
title: Keep every crate's JUnit report after a full test run
status: todo
type: bug
discovered_from: mara-kf2tkp
created_at: 2026-12-24T10:06:01Z
---

Goal: after the registered `test` command, the nextest reports cover every test that ran, so `mara results read` and the `test-execution` view can account for all of them.

Context: `.config/nextest.toml` writes `target/nextest/default/junit.xml` for every invocation. `pnpm run test` runs nextest once per Nx project, so each crate's run replaces the file. After the adoption run of mara-kf2tkp the file held 777 cases of the `mara` crate; the 285 cases of the other crates were gone.

- [ ] Each crate's run keeps its own report, or one run writes one report for the workspace
- [ ] AGENTS.md names the report paths

The plugin runs one nextest per group and this repository's `junit.path` wins over the plugin's per-run tool configuration. The fix in the plugin is tracked as nxr-568zyn in convesoft/nx-rust.
