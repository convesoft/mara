---
title: Pin the test queries that find every title expression
status: done
type: bug
priority: high
discovered_from: mara-sbf41e
created_at: 2026-12-23T07:22:59Z
closed_at: 2026-12-23T07:48:36Z
---

## Goal

`mara code add javascript` and `typescript` pin a test query that finds `test(name as string, …)`, `test((name), …)` and the other expressions that `queries/*/tests.scm` gained in mara-sbf41e.

## Context

The catalog pins commit `3238eb1`, whose queries miss these titles. With such a test on the line of another test with a computed title, a case of the missed test still counts for the other one, and `tests-passed` can pass. A query can be pinned only at a commit on `main`, so this follows the merge. See `docs/results.mara.md`, "Test declarations".

## Tasks

- [x] Name the merged commit and the new checksums in `crates/mara/src/cli/code/catalog.toml` for JavaScript and TypeScript
- [x] Pin the new TypeScript query in `.mara/config.toml`
- [x] Remove the sentence about commit `3238eb1` from `docs/results.mara.md`
- [x] Tell projects that pin the old query to run `mara code add <language> --tests <commit>`

## Summary of Changes

- The catalog pins the JavaScript and TypeScript test queries at `f5de49e`, the merge of #208, and this repository pins the same TypeScript query.
- `docs/results.mara.md` tells projects pinned at `3238eb1` to run `mara code add <language> --tests <commit>` once, instead of the sentence about the catalog.
- With the published queries and Node's test runner, a passed `test((second), …)`, `test(second as string, …)` or `test(second!, …)` on the line of a linked `test(first, …)` is `ambiguous` and `tests-passed` fails. The ignored test that adds each catalog language from its real repository passes.

## Decisions made

- The Rust pin stays at `3238eb1`, because its query is the same.
