---
title: Pin the PostgreSQL test query in the catalog
status: in-progress
type: task
priority: high
tags:
  - p1
  - sql
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-xb8wrv
discovered_from: mara-xb8wrv
created_at: 2026-12-23T15:38:11Z
---

Pin the merged pgTAP test query in the catalog, so that `mara code add postgres` gives pgTAP discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-xb8wrv.

- [ ] Add `tests` with the merge commit of mara-xb8wrv and the checksum of `queries/postgres/tests.scm` to `[languages.postgres]` in `crates/mara/src/cli/code/catalog.toml`. The ignored test that adds each catalog language from its real repository then expects a test query for `postgres`.
- [ ] Remove `--tests <commit>` from the pgTAP guide in `docs/results.mara.md` and name `postgres` among the languages whose query `mara code add` pins.
- [ ] In a fresh project, run `mara code add postgres`, a real `pg_prove` run, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.
