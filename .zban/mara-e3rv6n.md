---
title: Pin the shell test query in the catalog
status: todo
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
---

Pin the merged shell test query in the catalog, so that `mara code add shell` gives Bats discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-q37pkp.

- [ ] Add `tests` with the merge commit of mara-q37pkp and the checksum of `queries/shell/tests.scm` to `[languages.shell]` in `crates/mara/src/cli/code/catalog.toml`. Extend the ignored test that adds each catalog language from its real repository.
- [ ] Remove `--tests <commit>` from the Bats guide in `docs/results.mara.md` and name `shell` among the languages whose query `mara code add` pins.
- [ ] In a fresh project, run `mara code add shell`, a real Bats run, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.
