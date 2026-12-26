---
title: Remove checks in the mara crate that guard states which cannot occur
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:50:54Z
closed_at: 2026-12-26T09:55:58Z
---

## Goal

Remove the checks in `crates/mara/src` that guard a state that cannot occur. Add no place that can panic and change nothing a user sees. The audit gave 22 findings in 16 files.

A check goes only on one of two grounds: a type rules the state out, or every writer of a private value establishes the invariant. A finding whose removal needs a new `expect` or index stays, with the type that would carry its invariant.

## Tasks

- [x] Apply the findings that have a ground
- [x] Record why the others stay
- [x] Pass `pnpm run checks` with the same count of tests

## Summary of Changes

Thirteen findings are applied and nine stay.

Applied, each with the ground on which the state cannot occur:

- `cli/daemon/server/http.rs`: the poll interval is a `c_int` constant, so no conversion can fail (type).
- `cli/mcp.rs`: only `HTTP` of `daemon start`, a `Run::Command`, has `Kind::Flag`, and `list_tools` lists document operations only. A flag now shares the arm of `Kind::Output` (one writer, `grep -rn 'Kind::Flag' crates`).
- `cli/relink.rs`: only `relink::rename` returns `invalid-argument`, for a new ID that fails `is_id`, and `item_rename` rejects that ID with the same predicate first (one writer, `grep -rn 'invalid-argument' crates`).
- `convert/documents.rs`, three findings: the link filter repeated the `Option` that the next line handles. `cell` and its fallback `escape` gave the same text for every value. An empty rest has no first line. These hold for every input.
- `inputs.rs`, two findings: `Inputs::generation` turns `Scan` into `List` before each `Derivation::Request`, so a derivation never holds a scan. `Code` without reads comes only from `Code::default()`, whose patterns are empty, so no language matches and no caller passes `code` as true.
- `rules/explain.rs`: `ended` was set only where the sender was taken, so the sender alone tells it.
- `rules/invariants.rs`: the plan holds each program path once and `evaluation::key` hashes the path, so the map of one validation never had a hit.
- `rules/sandbox.rs`: `str::split` always yields a first part.
- `system/memory.rs`: the four callers of `Tree::take` look the node up under the same borrow. The `expect` behind the lookup is now an error.
- `watch.rs`: the sync keeps the map that it looked up under the lock. It still looks again after it takes the lock again.

Left, because removing the check needs an `expect` or an index, which would turn a quiet fallback into a crash:

- `cli/author/session.rs`, the basis of a code edit: needs a `CodeEdit` that carries its basis.
- `cli/code.rs`, the UTF-8 check of the configuration: needs a parser that returns the text it checked.
- `cli/daemon/server/http.rs`, the access of a connection: needs a listening daemon type whose access is not optional.
- `cli/read.rs`, the schema of a project without errors: needs a valid project type with its schema and path.
- `convert.rs`, the code of a refusal: needs a diagnostic whose code is `&'static str`.
- `convert/documents.rs`, the title of a converted item: needs a title type that only a checked line can build.
- `rules/consumer.rs`, the columns of a consumer: needs a planned entry that carries the relations it checked.
- `rules/invariants.rs`, the rows of an invariant: needs rows typed by the planned outputs.
- `session.rs`, the eviction of outcomes: needs a store whose queue owns its outcomes.

Ruled out: moving those checks behind an assertion, because their values come from documents, configuration and files.

Reported bugs in `convert.rs`, `convert/documents.rs`, `inputs.rs`, `session.rs`, `watch.rs`, `cli/read.rs`, `cli/mcp.rs`, `cli/daemon/server/http.rs`, `rules/explain.rs` and `rules/sandbox.rs` keep their behavior.

Proof: the parts of `pnpm run checks` pass, run as separate commands: `checks:fast`, both `wasm32` checks and `mara:test:performance` (49 of 49). The 1,095 nextest and 253 Vitest cases have the same names as on the base. `verification-changes` and `test-changes` return only their `complete` row. No marker is lost or moved. No added line holds an `unwrap`, `expect`, assertion, index or slice.

Mara items: none change.
