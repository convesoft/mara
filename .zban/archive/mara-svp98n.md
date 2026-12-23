---
title: Pin the Go test query in the catalog
status: done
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
closed_at: 2026-12-23T18:20:57Z
---

Pin the merged Go test query in the catalog, so that `mara code add go` gives test discovery without `--tests`. A query can be pinned only at a commit on `main` ([test declarations](../docs/results.mara.md#test-declarations)), so this follows mara-hc1pff.

- [x] Add `tests` with the merge commit of mara-hc1pff and the checksum of `queries/go/tests.scm` to `[languages.go]` in `crates/mara/src/cli/code/catalog.toml`.
- [x] Remove `--tests <commit>` from the Go guide in `docs/results.mara.md`, and replace the sentence that lists the languages with a pinned query by the rule for all of them.
- [x] In a fresh project, run `mara code add go`, a real `go test -json`, `results read`, `test-results` and `tests-passed` without an override.

Implements REQ-TEST-DECLARATIONS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Summary of Changes

The catalog pins `queries/go/tests.scm` at `39951c3`, the merge of mara-hc1pff. `mara code add go` gives test discovery on its own, and the guide drops `--tests <commit>`. "Test declarations" no longer lists the languages with a pinned query, because every pin had to edit that sentence.

In a fresh project, `mara code add go` and a real Go 1.27.5 run gave each marked test its cases. `tests-passed` passed for the passing test and failed for the failing one of the same name in another package, and results of another candidate were `stale`. The ignored test that adds every catalog language from its real repository passes.

Mara items: REQ-TEST-DECLARATIONS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

## Decisions made

None.
