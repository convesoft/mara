---
title: Remove the checks in the engine that guard a state that cannot occur
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:50:34Z
closed_at: 2026-12-26T11:07:28Z
---

## Goal

Remove the checks in `crates/mara-engine/src` whose state a type or the only writer of a value rules out. Add no place that can panic and change nothing a user sees.

## Context

The audit lists 30 findings of the group `impossible-case` for the engine. A finding whose removal needs an index, an `expect` or an `unreachable!` where `main` falls back stays as it is: it needs a type that carries the invariant.

Known bugs in the edited code keep their behavior: `config.rs` prints the credentials of a refused repository URL, `read/node.rs` can mark a complete value as partial, and `program/parser.rs` names a misplaced `.include` or `.override` misleadingly.

## Tasks

- [x] Apply each finding that a type or one writer proves, and record why the others stay
- [x] Compare tests and verification links with the base
- [x] Run `checks:fast`, both `wasm32` checks and the performance suite

## Summary of Changes

17 of the 30 findings are applied, 3 of them in part, and 13 are skipped. The diff adds no `unwrap`, `expect`, `unreachable!` or assertion in product code, and no index or slice where `main` used a checked form. It removes one `expect`, in the reader of Soufflé diagnostics.

These checks stay, because their removal can panic or rests on a caller. Each needs the type named:

- `authoring/relations.rs`, the summary after an edit: an item reference that the read-back document resolves.
- `code.rs` and `code/outline.rs`, `max(1)` on line numbers: line starts that are never empty and begin at zero. `code/outline.rs`, a comment without a run: a comment that carries its run.
- `document/region.rs`, a missing open block and an empty unit: a reader state that holds the block, and a non-empty slice. The flush in `finish` rests on pulldown-cmark's balanced events.
- `evaluation/explain.rs`, a path into an axiom: a path that only leads through premises.
- `facts.rs`, an edge without a target: an edge that holds its MID. `validation/checks.rs`, an edge without a declaration: an edge that holds it.
- `fix.rs`, a title that cannot be written and a definition without users: a checked title, and a definition with its users.
- `program/parser.rs`, an empty aggregate body, and `program/resolve.rs`, a group with `;` in an aggregate: an aggregate body of one conjunction. `program/resolve.rs`, a record type without fields: a record kind that holds them.
- `snapshot/spelling.rs`, other numbers of edits and a word index out of range: an enum of one or two edits, and an index only the vocabulary makes.
- `write.rs`, a table without rows: a non-empty list. `write/read_back.rs`, a reversed splice: a range in order.

The count of component sizes in `cycles` of `validation/checks.rs` also stays. The audit's lookup no longer finds its line, so the campaign's rule skips it.

## Proof

- `pnpm run checks:fast` passes with 1,095 nextest and 253 Vitest cases, as many as on the base.
- `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.
- `verification-changes` and `test-changes` against 50f1dafc return only their `complete` rows, with 1,299 tests on both sides. No marker is lost.
- `mara:test:performance` passes all 49 tests on the four fast cores of an M1. Without that limit it failed twice in `scaling::per_row_growth_per_doubling`, and once also in `results::results_read_growth_per_doubling`, each time on another corpus. The code of `main` fails the same two tests on that device, whose slow and fast cores mix the timings.

Ruled out: an index or `expect` in place of a fallback, and a loop without its bound in the walk of type aliases.
