---
title: Pin the test queries that find every title expression
status: in-progress
type: bug
priority: high
discovered_from: mara-sbf41e
created_at: 2026-12-23T07:22:59Z
---

## Goal

`mara code add javascript` and `typescript` pin a test query that finds `test(name as string, …)`, `test((name), …)` and the other expressions that `queries/*/tests.scm` gained in mara-sbf41e.

## Context

The catalog pins commit `3238eb1`, whose queries miss these titles. With such a test on the line of another test with a computed title, a case of the missed test still counts for the other one, and `tests-passed` can pass. A query can be pinned only at a commit on `main`, so this follows the merge. See `docs/results.mara.md`, "Test declarations".

## Tasks

- [ ] Name the merged commit and the new checksums in `crates/mara/src/cli/code/catalog.toml` for JavaScript and TypeScript
- [ ] Pin the new TypeScript query in `.mara/config.toml`
- [ ] Remove the sentence about commit `3238eb1` from `docs/results.mara.md`
- [ ] Tell projects that pin the old query to run `mara code add <language> --tests <commit>`
