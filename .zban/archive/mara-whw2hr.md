---
title: Write JSON lists and item summaries in one place
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:08:07Z
closed_at: 2026-12-25T20:12:46Z
---

## Goal

`mara` and its engine build JSON lists and item summaries in one place each. Every command prints the same bytes as before.

## Context

Unit `X10` of the slop audit merges eight duplicates in `crates/mara-engine/src` and `crates/mara/src`.

- A list of strings in JSON: a helper in `read/page.rs`, and copies in `authoring.rs`, `cli/convert.rs`, `cli/daemon.rs`, `cli/init.rs` and `cli/relink.rs`.
- The summary of an item in JSON: `ItemSummary` in `read/node.rs`, and a copy in `cli/relink.rs`.
- The full list of diagnostics in JSON: `cli.rs` and `cli/relink.rs`. The engine's page writer bounds its list and adds a total, so it stays separate.
- The items that one ID or MID names: `cli.rs` removed repeats that the snapshot already leaves out.

Mara items: REQ-RENAME-ID, REQ-CLI-MCP-PARITY. Neither changes.

## Tasks

- [x] Merge the eight duplicates
- [x] Show that every output stays the same
- [x] Pass `pnpm run checks:fast` and both `wasm32` checks

## Summary of Changes

All eight findings are merged. No pair differed in what it prints, so no behavior had to win.

- `Object::strings` in the engine's `json.rs` writes every list of strings. The helper in `read/page.rs` and the five copies are gone. `read/query.rs` and `read/schema_view.rs` call it too.
- `ItemSummary::json` is public. `item move` replaces the path and line of the summary, and `item rename` its ID.
- `write_diagnostics` in `cli.rs` writes the full list for failures, `item move` and `item rename`.
- `resolve_item` reads the snapshot's list without a copy, because `Snapshot` holds each item once per ID and MID.

Proof:

- A script ran the same requests with the debug builds of the base and of this change in disposable projects, and compared status, stdout, stderr and the files left behind. It made 577 comparisons and none differs. They cover the CLI in both formats, the MCP tools and `daemon status`, with no row, one row, several rows and failures. The script masks new MIDs, process numbers and the build in a runtime path. It refuses two identical binaries.
- `pnpm run checks:fast` passes with 1,066 nextest cases, as many as at the base. `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.

Ruled out: the engine's page writer for the diagnostics of the CLI, because it shortens the list and adds a total.
