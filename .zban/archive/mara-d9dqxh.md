---
title: Keep every crate's JUnit report after a full test run
status: done
type: bug
discovered_from: mara-kf2tkp
created_at: 2026-12-24T10:06:01Z
closed_at: 2026-12-24T11:22:32Z
---

Goal: after the registered `test` command, the nextest reports cover every test that ran, so `mara results read` and the `test-execution` view can account for all of them.

Context: `.config/nextest.toml` writes `target/nextest/default/junit.xml` for every invocation. `pnpm run test` runs nextest once per Nx project, so each crate's run replaces the file. After the adoption run of mara-kf2tkp the file held 777 cases of the `mara` crate; the 285 cases of the other crates were gone.

- [x] Each crate's run keeps its own report, or one run writes one report for the workspace
- [x] AGENTS.md names the report paths

The plugin runs one nextest per group and this repository's `junit.path` wins over the plugin's per-run tool configuration. The fix in the plugin is tracked as nxr-568zyn in convesoft/nx-rust.

## Summary of Changes

- Upgraded `@convesoft/nx-rust` to 1.0.0-rc.4, which keeps each crate's report at `target/nx-rust/junit/<crate>.xml` (nxr-568zyn).
- Removed `junit.path` from `.config/nextest.toml`, because the repository's path took precedence over the plugin's.
- AGENTS.md names the new paths.

Checks: `pnpm run test` exits 0 and leaves six reports that hold 1,062 cases (`mara` 777, `mara-engine` 223, `mara-in-process` 51, `docs-checks` 11, and none for `mara-node` and `mara-wasm`). `mara results read` accepts the six files together and the `test-execution` view reads its output. `pnpm run checks:fast` exits 0.
