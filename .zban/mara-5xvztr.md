---
title: "The Node addon build: nx-rust's plain build or napi-build"
status: in-progress
type: task
tags:
  - maintainer
  - question
related:
  - mara-9a1zjp
discovered_from: mara-vfkgbs
created_at: 2026-11-25T15:24:51Z
---

Goal: confirm whether `crates/mara-node` should keep nx-rust's plain `build` target (`artifacts = []`, `ADR-NAPI-RS-ADDON`) or switch to nx-rust's `napi-build` target.

Context: `mara-vfkgbs` built the Node addon (`crates/mara-node`) with napi-rs using nx-rust's plain `build` target (`artifacts = []`) instead of nx-rust's `napi-build` target. `napi-build` would pull in `@napi-rs/cli` and generate a JS loader and `.d.ts` declarations that `@convesoft/mara` does not use (it has its own dispatcher lookup and hand-written `operations.d.ts`).

Options:
- [ ] Keep nx-rust's plain `build` with `artifacts = []` (recommended; provisional until answered). A switch would affect `crates/mara-node/Cargo.toml`, `mara:test` and `pack-native` in `packages/mara-npm/project.json`. Check the release addon path used by `pack.mjs`.
- [ ] Switch to nx-rust's `napi-build` target, matching nx-rust's own N-API workflow.

See REQ-NODE-LIBRARY.
