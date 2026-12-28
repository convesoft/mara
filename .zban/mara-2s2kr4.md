---
title: Ship the licenses of the native libraries with the Blood executable
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-f6r7jf
discovered_from: mara-f6r7jf
created_at: 2026-12-28T20:48:11Z
---

A package with the Blood executable must carry the licenses of tree-sitter, Wasmtime, its crates, curl and OpenSSL. `scripts/native/build.sh` collects them, but `packages/mara-npm/scripts/pack.mjs` packs only those of the Rust build. This path is sensitive, so its review is `thermo-nuclear-review`.

Mara items: ADR-PORT-LIBRARIES, REQ-RUN-WITHOUT-TOOLCHAIN.

- [ ] Make the packing step take the licenses that belong to the executable it packs, and refuse one without them. The packages of the Rust build stay byte for byte the same.
- [ ] Show in a disposable copy that a missing or changed license stops the packing. Run the package tests and dev checks. Do not publish anything.
