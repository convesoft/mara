---
title: Pin the Python test query in the catalog
status: todo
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
---

Pin the merged Python test query in the catalog, so that `mara code add python` gives test discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-d0qtms.

- [ ] Add `tests` with the merge commit of mara-d0qtms and the checksum of `queries/python/tests.scm` to `[languages.python]` in `crates/mara/src/cli/code/catalog.toml`. Extend the ignored test that adds each catalog language from its real repository.
- [ ] Remove `--tests <commit>` from the pytest guide in `docs/results.mara.md` and name Python among the languages whose query `mara code add` pins.
- [ ] In a fresh project, run `mara code add python`, a real pytest run, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.
