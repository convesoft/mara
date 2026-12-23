---
title: Pin the Python test query in the catalog
status: done
type: task
priority: critical
tags:
  - p0
  - python
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-d0qtms
discovered_from: mara-d0qtms
created_at: 2026-12-23T11:00:46Z
closed_at: 2026-12-23T11:59:03Z
---

Pin the merged Python test query in the catalog, so that `mara code add python` gives test discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-d0qtms.

- [x] Add `tests` with the merge commit of mara-d0qtms and the checksum of `queries/python/tests.scm` to `[languages.python]` in `crates/mara/src/cli/code/catalog.toml`. Extend the ignored test that adds each catalog language from its real repository.
- [x] Remove `--tests <commit>` from the pytest guide in `docs/results.mara.md` and name Python among the languages whose query `mara code add` pins.
- [x] In a fresh project, run `mara code add python`, a real pytest run, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Summary of Changes

`mara code add python` pins the test query of commit `fdfadd6`, the merge of mara-d0qtms.

Verified with `pnpm run checks` and the ignored test that adds each catalog language from its real repository. In a fresh project, `mara code add python` without `--tests` pinned the query. After a real pytest 9.2.0 run, `test-results` showed the cases of both marked tests, and `tests-passed` passed for the passing one and failed for the failing one.

Mara items: REQ-TEST-DECLARATIONS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-OWN-TEST-QUERIES.

## Decisions made

None.
