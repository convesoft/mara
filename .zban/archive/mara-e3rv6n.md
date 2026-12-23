---
title: Pin the shell test query in the catalog
status: done
type: task
priority: critical
tags:
  - p0
  - shell
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-q37pkp
discovered_from: mara-q37pkp
created_at: 2026-12-23T11:46:28Z
closed_at: 2026-12-23T13:32:07Z
---

Pin the merged shell test query in the catalog, so that `mara code add shell` gives Bats discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-q37pkp.

- [x] Add `tests` with the merge commit of mara-q37pkp and the checksum of `queries/shell/tests.scm` to `[languages.shell]` in `crates/mara/src/cli/code/catalog.toml`. Extend the ignored test that adds each catalog language from its real repository.
- [x] Remove `--tests <commit>` from the Bats guide in `docs/results.mara.md` and name `shell` among the languages whose query `mara code add` pins.
- [x] In a fresh project, run `mara code add shell`, a real Bats run, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Summary of Changes

The catalog pins `queries/shell/tests.scm` at `bc4a8e0`, the merge of mara-q37pkp. `mara code add shell` gives Bats discovery on its own, and the guide drops `--tests <commit>`.

In a fresh project, `mara code add shell` and a real Bats 1.13.0 run over a Bash script and a POSIX sh script gave each marked test its case. `tests-passed` passed for the passing one and failed for the failing one of the same title in another file. The ignored test that adds every catalog language from its real repository now expects a test query for `shell`, and it passes.

Mara items: REQ-TEST-DECLARATIONS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Decisions made

None.
