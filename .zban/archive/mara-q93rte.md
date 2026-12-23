---
title: Pin the Apex test query in the catalog
status: done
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
closed_at: 2026-12-23T19:51:55Z
---

Pin the merged Apex test query in the catalog, so that `mara code add apex` gives test discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-191mtb.

- [x] Add `tests` with the merge commit of mara-191mtb and the checksum of `queries/apex/tests.scm` to `[languages.apex]` in `crates/mara/src/cli/code/catalog.toml`.
- [x] Remove `--tests <commit>` from the Apex guide in `docs/results.mara.md`.
- [x] In a fresh project, run `mara code add apex`, `results read` on a report of the Salesforce CLI, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Summary of Changes

The catalog pins `queries/apex/tests.scm` at `72c1dce`, the merge of mara-191mtb. `mara code add apex` gives test discovery on its own, and the guide drops `--tests <commit>`.

The Salesforce commands of the guide ran as written in a new scratch org, which is deleted. In a fresh project, `mara code add apex` and that report gave each marked test its case. `tests-passed` passed for the three contracts whose tests passed. It failed for failing tests, a failed `@TestSetup` and markers on helpers. Results of another candidate were `stale`. The ignored test that adds every catalog language from its real repository passes.

Mara items: REQ-TEST-DECLARATIONS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Decisions made

None.
