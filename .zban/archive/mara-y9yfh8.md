---
title: Pin the PostgreSQL test query in the catalog
status: done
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
closed_at: 2026-12-23T19:08:23Z
---

Pin the merged pgTAP test query in the catalog, so that `mara code add postgres` gives pgTAP discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-xb8wrv.

- [x] Add `tests` with the merge commit of mara-xb8wrv and the checksum of `queries/postgres/tests.scm` to `[languages.postgres]` in `crates/mara/src/cli/code/catalog.toml`. The ignored test that adds each catalog language from its real repository then expects a test query for `postgres`.
- [x] Remove `--tests <commit>` from the pgTAP guide in `docs/results.mara.md`. The test declarations no longer list the languages, but point to the catalog.
- [x] In a fresh project, run `mara code add postgres`, a real `pg_prove` run, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Summary of Changes

The catalog pins `queries/postgres/tests.scm` at `b16c4f9`, the merge of mara-xb8wrv, so `mara code add postgres` gives pgTAP discovery without `--tests`. The pgTAP guide drops that option.

In a fresh project, `mara code add postgres`, a real `pg_prove` 3.37 run against PostgreSQL 17 with pgTAP 1.3, `results read`, `test-results` and `tests-passed` ran as the guide says. A passing assertion and a passing function of `runtests()` passed the gate. A failed assertion, two failed ones whose last argument another assertion reports as its description, and one that did not run failed it. The ignored test that adds every catalog language from its real repository passes.

Mara items: REQ-TEST-DECLARATIONS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Decisions made

None.
