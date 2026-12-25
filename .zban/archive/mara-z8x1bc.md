---
title: Share the run and project fixtures of authoring, reads and relink
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:16:57Z
closed_at: 2026-12-25T19:21:18Z
---

The authoring, reads and relink suites of `mara` each hold their own copy of the disposable project, and authoring and reads each hold their own copy of the finished-process record. Outcome: the three suites take them from one shared place and test exactly what they test today.

This is unit X01 of the cross-area merges. It follows ADR-TEST-SUPPORT-MODULES.

- [x] `crates/mara/tests/support/project.rs` holds `Project` for the three suites
- [x] `crates/mara/tests/support/run.rs` holds `Run` and `finish` for authoring and reads
- [x] `mid` is one `format!` in authoring and in reads
- [x] Each suite runs the same tests by name as before
- [x] A broken step in each support file fails a named test

## Summary of Changes

`support/project.rs` holds `Project` with `directory`, `configured`, `root`, `path`, `write` and `read`. `support/run.rs` holds `Run` with `ok` and `json`, and `finish`. Each suite keeps its own configuration, schema, temporary directory prefix, command and other checks. The copies were equal except for the prefix and the constants, so no behavior had to win over another.

Proof:

- `pnpm run checks:fast` passes. It runs the same 1,066 Rust and 248 npm tests by name as the base 40f577da.
- `pnpm nx run mara:test --test <suite>` passes for authoring (32 tests), reads (43) and relink (24), the counts of the base.
- `verification-changes` and `test-changes` against the base give only their `complete` row. No `@mara` marker is lost or moved.
- With `Run::ok` requiring status 1, `reads` fails, for example in `schema::schema_get_of_a_type_returns_it_as_declared`.
- With `Project::configured` writing no schema, `relink` fails, for example in `moving::moves_before_an_existing_anchor`.
- The old and new `mid` algorithms, compared in a script, agree for 200,001 numbers, including the largest `u32`.

Ruled out: a shared `mid`. It is one `format!` now, relink does not use it, and an include would cost as many lines as it saves. The engine's copy stays, because it is in another crate.
