---
title: Match nextest cases in modules with a path attribute
status: done
type: feature
discovered_from: mara-m07j1y
created_at: 2026-12-22T17:05:56Z
closed_at: 2026-12-22T17:19:20Z
---

A case whose module is loaded with `#[path]` has a declaration that Mara did not find. `unmatched-cases` also gave one state for an unknown crate and for a test that source does not declare.

- [x] Follow `#[path]` from the module declaration to its file
- [x] Separate `unknown_crate` from `no_declaration`
- [x] Remove the `verifies` marker from the helper `compare` in crates/mara/tests/code/main.rs

## Summary of Changes

- The Rust test query and the fact `test_module` give each `#[path]` module outside other inline modules, and lean's rules follow it to its file.
- `unmatched-cases` separates `unknown_crate` from `no_declaration`. A case whose name no Rust function can have is now in the crate root of its binary.
- The helper `compare` no longer has a `verifies` marker.

## Decisions made

- A `#[path]` module inside an inline module gives no row, because its directory depends on how the crate reaches the file.
