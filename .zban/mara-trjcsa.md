---
title: Declare the shared Nx settings of the targets once
status: in-progress
type: task
tags:
  - slop-audit
related:
  - mara-6z7bjs
created_at: 2026-12-25T19:45:10Z
---

## Goal

The Nx settings that targets repeat exist once, and every target does what it does today. Unit X17 of the audit cleanup, for ADR-NX-RUST-TASKS.

## Context

- `mara:test` and `mara:validate` list the same 14 inputs: `TMPDIR`, the 12 test hooks and the Soufflé probe (config-01/f3). mara-6z7bjs asks for one shared input.
- `mara-wasm:build` declares an output that nx-rust 1.0.0-rc.8 already infers (config-01/f2).
- `nx.json` repeats the defaults of Nx and its plugins, and names two inputs that no target needs (config-01/f4).
- The two Vitest `tsconfig.json` files repeat nine options (config-01/f6, node-host-tests-05/f1). A shared root file would change which files invalidate a cache. That is out of scope here.

## Tasks

- [ ] One named input for both targets
- [ ] Remove the repeated output and the repeated defaults
- [ ] Compare what Nx resolves for every target before and after
- [ ] Pass the local checks
