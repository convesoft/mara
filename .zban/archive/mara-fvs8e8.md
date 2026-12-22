---
title: Download and pin test queries with code add
status: done
type: feature
discovered_from: mara-m07j1y
created_at: 2026-12-22T17:05:56Z
closed_at: 2026-12-22T17:27:34Z
---

The maintainer wants test queries delivered like a grammar's `tags.scm`: downloaded and pinned, not compiled into Mara. A fixed query then needs no Mara release.

- [x] Serve the query from `main` (#187) and pin the merged commit in the catalog, .mara/config.toml and docs/results.mara.md
- [x] Let `mara code add <language>` fetch, verify, cache and pin it, also for a project that pins only a grammar, and let `--tests <commit>` choose another commit
- [x] Report a pinned query that is missing, altered or does not fit the grammar
- [x] Remove the queries from the binary

## Decisions made

- ADR-OWN-TEST-QUERIES: the query lives in this repository and is pinned by a whole commit hash with its own checksum, apart from the grammar. The maintainer chose the download and the commit hash.
- A pinned query that cannot be used makes its grammar unavailable, so the gate reports `unavailable` and not a missing test.

## Summary of Changes

- `mara code add <language>` fetches `queries/<language>/tests.scm` at a commit of this repository, checks it, caches it and pins it as `tests = { commit, checksum }`. `--tests <commit>` replaces the pin.
- The binary holds no query. The catalog names the commit that #187 got on `main`.
- With an empty cache, `mara code add rust` fetched the grammar and the query from GitHub, and `project validate` passed.
