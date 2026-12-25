---
title: Hold each repeated rule and helper of the mara crate once
status: in-progress
type: task
tags:
  - slop-audit
related:
  - mara-dxc5wm
created_at: 2026-12-25T20:37:29Z
---

## Goal

The sources of the `mara` crate hold each repeated rule and helper once. Every command behaves and prints exactly as before.

## Context

Unit `merge:mara-src` of the slop audit lists 32 duplicates in 21 files of `crates/mara/src`. One is left out: `mara-src-17/f2` would change what `--id --debug-stats` prints, which `mara-dxc5wm` tracks.

## Tasks

- [ ] Merge the confirmed duplicates
- [ ] Show that every output stays the same
- [ ] Break each shared function and see a named test fail
- [ ] Pass `pnpm run checks:fast`, both `wasm32` checks and the performance test
