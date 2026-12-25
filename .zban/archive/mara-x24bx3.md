---
title: Remove repeated steps in the engine
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:23:16Z
closed_at: 2026-12-25T18:30:09Z
---

## Goal

Seven places in `crates/mara-engine/src` that repeat the same steps use one copy each. The engine behaves and performs as before. This is unit `X13` of the slop audit's cross-area merges.

Mara items: REQ-NEAR-LINEAR-SCALING. None changes.

## Tasks

- [x] `document/region.rs`: a start tag uses the end tag's list of inline kinds through `Tag::to_end`.
- [x] `hash.rs`: `Hash::from_hex` decodes with BLAKE3's own parser.
- [x] `pattern.rs`: `Patterns::is_match` calls `is_match_among` with every pattern.
- [x] `program/tests.rs`: both admission helpers share one that takes the declarations.
- [x] `read/query.rs`: `query_rows` builds the set of named MIDs once.
- [x] `read/tests.rs`: `mid` formats the number as hexadecimal.
- [x] `validation/checks.rs`: a cycle's members come from its first edges.

## Differences between the copies

- BLAKE3's parser accepts uppercase digits and `Hash::from_hex` does not. The stricter rule wins: `from_hex` still rejects uppercase before it decodes.
- The other six pairs give equal results. For cycles, every member of a cycle has an edge inside it, and the edges arrive in the order of their source items, so the first edges name the same items in the same order as the sorted members.

## Known bugs left as they are

The audit reports bugs in functions of these files that this change does not touch, among them unbounded quotes and path decoding in `validation/checks.rs`.

## Summary of Changes

All seven duplicates are merged, which removes 43 lines net. No test, marker or Mara item changed.

- `pnpm run checks` passes. It includes both `wasm32` checks and the 49 performance tests.
- 1,066 nextest and 236 Vitest cases ran before and after.
- `verification-changes` and `test-changes` against commit 95ba76cf report no lost test, check or marker.

Ruled out: calling `blake3::Hash::from_hex` alone, because it accepts uppercase digits, and changing the signature of `selected_rows`, because the CLI's export calls it without a set of MIDs.
