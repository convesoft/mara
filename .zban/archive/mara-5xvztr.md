---
title: "The Node addon build: nx-rust's plain build or napi-build"
status: done
type: task
tags:
  - maintainer
  - question
related:
  - mara-9a1zjp
discovered_from: mara-vfkgbs
created_at: 2026-11-25T15:24:51Z
closed_at: 2026-12-15T14:50:20Z
---

- [x] Choose between nx-rust’s plain `build` and `napi-build` for the Node addon in stable 0.4.0.
- [x] Trace the test and package builds and exercise the packed Node API.

## Decisions made

Under delegated maintainer authority, keep `artifacts = []` in `crates/mara-node/Cargo.toml`. Plain `build` produces the napi-rs `cdylib` specified by ADR-NAPI-RS-ADDON and ADR-NODE-NATIVE-ADDON. The ESM client uses the dispatcher’s platform and exact-version checks and exposes the typed operations in `lib/operations.d.ts` (REQ-NODE-LIBRARY).

Reject nx-rust 1.0.0-rc.2’s `napi-build` target. It requires a crate-local `package.json` and `@napi-rs/cli` 3.4+ within major 3. It copies the library to a platform-qualified `.node` file and, with this crate’s derive defaults, generates `index.js` and `index.d.ts`. The loader duplicates platform selection and the declarations describe the internal `call` binding. The Rust `napi-build` crate remains a dependency of `napi`.

## Summary of Changes

Closed the build question without changing the product or authorizing publication.

- Nx resolves `mara:test` to `mara-node:build` and `target/debug/libmara_node.so`. The host tests install it as `bin/mara.node`. The isolated first-call test remains in place (ADR-NODE-VALIDATION-TIMING).
- `mara-npm:pack-native:release` selected both `mara:build:release` and `mara-node:build:release`. The Linux x64 tarball’s `bin/mara.node` matched `target/release/libmara_node.so` byte for byte. The `pack-dispatcher` tarball’s loader, ESM client and handwritten types matched their sources.
- On omahawk (Linux x64, Node 26.15.0, glibc 2.44), the local 0.4.0-rc.2 tarballs installed offline with scripts disabled. The embedded client initialized a project, created a requirement and returned it from `grounding` with one rule program run. It rejected a mismatched native package version.
- `verify-install` passed 15 cases and failed only the glibc 2.35 symbol checks for `mara`, `souffle` and `mara.node`. The target remains Node 26.1.0+ on Linux x64 and arm64 with glibc 2.35+. This run did not verify arm64 or the minimum versions. ADR-LINUX-BUILD-IMAGE specifies Ubuntu 22.04 builds for both architectures.
