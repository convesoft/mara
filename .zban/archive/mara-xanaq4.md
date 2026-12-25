---
title: Keep name, ID and quoting rules in the engine
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:04:45Z
closed_at: 2026-12-25T20:26:28Z
---

## Goal

The rules for what a name and an ID may be, how long text is quoted, and how rows are ordered exist once, in the engine. `mara` accepts, refuses and prints exactly what it does today. This is unit `X12` of the slop audit's cross-area merges.

Mara items: REQ-EXPLAIN-OUTCOMES, REQ-PROGRAM-FAULTS-REPORTED, REQ-CONVERT-DIRECTIVE-CORPUS and REQ-BROWSER-LOCAL-WORKSPACE cover the edited code. None changes.

## Tasks

- [x] `convert/scan.rs`: the conversion reads IDs with the engine's `validation::is_id`.
- [x] `convert/schema.rs`: `convert::is_name` is the engine's `schema::is_name`.
- [x] `rules/explain.rs`: explanations quote Soufflé with the engine's `evaluation::quote`.
- [x] `evaluation/souffle.rs` and `evaluation.rs`: `str::floor_char_boundary` replaces two loops.
- [x] `evaluation.rs`: `compare_rows` uses the derived order of `Value`.
- [x] `mara-wasm`: refused calls use `cli::tool::rejected`, and `unframe` splits with `split_at_checked`.
- [x] Compare the old copies and the shared function on edge inputs for each pair.

## Differences between the copies

None. Each old copy and the shared function agree on every generated input.

- IDs and names: 10,845,249 strings. They are every string of up to 6 characters over `a z A Z 0 9 - _`, space, `é` and a backtick, every Unicode character at each position of a short name, and long texts of up to 200,000 bytes.
- Quotes: 2,400 texts around the limit of 4,096 bytes, with characters of 1 to 4 bytes across it.
- Caret offsets: 182 offsets in short lines, also inside characters and past the end.
- Row order: 1,418,481 pairs of rows, with mixed types, prefixes and the extreme numbers.
- The two `rejected` functions had the same body. `unframe` was compared by reading.

## Known bugs left as they are

The guard and the error-hiding findings of the audit in these files belong to other work.

## Summary of Changes

All nine findings are applied, which removes 28 lines net with two new tests included. The engine had no test of the 4,096-byte quote or of the row order, so `quotes_whole_characters_up_to_the_limit` and `rows_are_ordered_column_by_column` keep a table for each. Its existing tables cover IDs and names.

- `pnpm run checks:fast`, `mara-engine:build:wasm32`, `mara-wasm:lint:wasm32` and `mara:test:performance` pass.
- 1,066 nextest and 248 Vitest cases ran before, 1,068 and 248 after.
- `verification-changes` and `test-changes` against commit 679f1268 report no lost test, check or marker.

Ruled out: `Failure::rejected` of the CLI for the refused calls of `mara-wasm`, because it adds advice about the usage to the message.
