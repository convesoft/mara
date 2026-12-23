---
title: Pin the Go test query in the catalog
status: in-progress
type: task
priority: high
tags:
  - p1
  - go
  - test-results
parent: mara-yp4pek
blocked_by:
  - mara-hc1pff
discovered_from: mara-hc1pff
created_at: 2026-12-23T15:24:30Z
---

Pin the merged Go test query in the catalog, so that `mara code add go` gives test discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-hc1pff.

- [ ] Add `tests` with the merge commit of mara-hc1pff and the checksum of `queries/go/tests.scm` to `[languages.go]` in `crates/mara/src/cli/code/catalog.toml`.
- [ ] Remove `--tests <commit>` from the Go guide in `docs/results.mara.md`, and replace the sentence that lists the languages with a pinned query by the rule for all of them.
- [ ] In a fresh project, run `mara code add go`, a real `go test -json`, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.
