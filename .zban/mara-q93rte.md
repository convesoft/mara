---
title: Pin the Apex test query in the catalog
status: todo
type: task
priority: high
tags:
  - p1
  - apex
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-191mtb
discovered_from: mara-191mtb
created_at: 2026-12-23T18:22:39Z
---

Pin the merged Apex test query in the catalog, so that `mara code add apex` gives test discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-191mtb.

- [ ] Add `tests` with the merge commit of mara-191mtb and the checksum of `queries/apex/tests.scm` to `[languages.apex]` in `crates/mara/src/cli/code/catalog.toml`.
- [ ] Remove `--tests <commit>` from the Apex guide in `docs/results.mara.md`.
- [ ] In a fresh project, run `mara code add apex`, `results read` on a report of the Salesforce CLI, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.
