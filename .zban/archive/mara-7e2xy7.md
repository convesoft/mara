---
title: Merge the repeated helpers in the engine's read and write tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:55:29Z
closed_at: 2026-12-25T20:58:33Z
---

## Goal

The tests of the engine's read, write, document, relink and snapshot modules hold each repeated helper once, and catch every break that they caught before.

## Context

An audit found 34 duplicates in 17 files of `crates/mara-engine/src`. mara-955777 merged the 23 in product code. These are the 11 in the test modules. No behavior and no Mara item changes.

## Tasks

- [x] Merge the 11 duplicates
- [x] Break the engine and compare which tests fail before and after

## Summary of Changes

All 11 duplicates are merged, which removes 81 lines net. `document::tests` lends `parse_text` and `problems` to the writer's tests, and `snapshot::tests` lends `input` to the read, relink and writer tests. Both modules are now `pub(crate)`, in test builds only.

### Proof

- 33 breaks of the engine ran against the old and the new tests. 22 fail at least one test, and for 21 of them the same tests fail before and after.
- The other break makes front matter without an end report an item. `skips_yaml_front_matter_at_the_start` fails before and after. `reports_each_item_anchor_in_front_matter` no longer does, because its repeated loop moved into the first test.
- `pnpm run checks:fast`, `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass. 1,070 nextest and 248 Vitest cases run, as before. The performance test did not run again, because only test modules change.
- `verification-changes` and `test-changes` return only their `complete` rows. No marker is lost.

Ruled out: one shared schema helper for these modules, because each has its own schema and no finding asks for it.
