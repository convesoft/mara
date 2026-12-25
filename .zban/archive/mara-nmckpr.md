---
title: Unify third-party features across the workspace with cargo-hakari
status: done
type: task
created_at: 2026-12-25T12:40:42Z
closed_at: 2026-12-25T12:47:20Z
---

Goal: a command for one crate reuses the third-party builds of a workspace command, so that agents do not wait for the same crates twice.

Context: asked for by the maintainer on 2026-12-25 in an audit of slow tool calls, with the condition to check whether the release binary grows. Implements ADR-HAKARI-FEATURES.

- [x] Generate the hack crate and let nx-rust use it
- [x] Compare the size and the output of the release artifacts with `main`
- [x] Pin cargo-hakari in CI

The keys of the Cargo caches in `checks.yml` and `coverage.yml` include the manifest of the hack crate, as the maintainer asked. The tool itself has no cache: the same step for cargo-nextest, a prebuilt download, takes about 0.6 s.

## Summary of Changes

- Every crate depends on the generated `crates/workspace-hack`, and nx-rust checks that it is current. CI installs cargo-hakari 0.9.39 as a prebuilt binary with a pinned checksum.
- After a workspace build, `cargo nextest run --package=mara --no-run` takes 0.2 s and compiles no third-party crate. Before, it took 22.8 s and compiled 43.
- Stripped release sizes, `main` to this branch: `mara` 24,211,200 to 24,211,520 bytes, the Node addon 25,010,592 to 25,010,848, the browser module 4,735,449 to 4,735,457. The 14 compared JSON and MCP outputs are identical.
- Proof: `pnpm run checks:fast` exits 0.
- Ruled out: the default `unify-target-host`, which made `mara` 0.7% larger and reordered keys in the MCP tool list. Cargo's `resolver.feature-unification`, which needs a nightly toolchain. Turning Cargo's `unused_dependencies` lint off for every crate that uses the hack crate, because an import of it keeps the lint for their other dependencies. Leaving `mara-wasm` out through `final-excludes`, because nx-rust then falls back to `workspace-build` with only a warning and never runs `hakari-check`.
