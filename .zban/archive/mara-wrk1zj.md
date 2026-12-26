---
title: Reject a malformed registry answer or checksum record in the release scripts
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T13:28:23Z
closed_at: 2026-12-26T13:37:00Z
---

## Goal

Two release scripts stop accepting a malformed input as a good one. Every input that worked before gives the same result.

## Context

Unit `fix:build-ci-scripts` of the cleanup: findings `build-ci-01/f6`, `f7` and `f9`. They are the reported bugs `build-ci-01/b2`, `b3` and `b5`.

The ground is text of the page Distribution and no Mara item, so the tests have no marker:

- f6: "Existing versions or Git tags stop preparation." A garbled answer that reads as absence lets preparation go on.
- f7: "Publication uses npm Trusted Publishing with provenance, records existing dist-tags". A `false` field was recorded as no tags.
- f9: "Verify both Linux builds, package contents, SHA-256 checksums". A checksum that contradicts another job's was dropped.

## Tasks

- [x] `npm-registry.sh` takes a body only when it holds exactly one JSON document, with jq 1.6 and with later versions (f6).
- [x] `npm-registry.sh` rejects `"dist-tags": false`. A missing or `null` field still means no tags (f7).
- [x] `release-tarballs.sh collect` reads a last record line without a newline (f9).

## Out of scope

`build-ci-02/f6` and `build-ci-02/f7` are deferred. The text of each Soufflé build script is part of the key of the Soufflé cache, so an edit forces a rebuild on every machine and in CI.

## Summary of Changes

- **f6.** Both checks of `npm-registry.sh` read the body with `jq -s` and require one document. Before, a second document hid a malformed first one, and with jq 1.6 an empty body passed. Either could read as an absent version.
- **f7.** The check takes `dist-tags` only as an object, `null` or missing. Before, `false` printed `{}`.
- **f9.** `collect` also reads a last line that has no newline. A checksum that contradicts another job's and a cut checksum now fail with the existing messages. A whole last line is accepted, where before it was dropped.

The new failures use the messages, the five tries and the exit status 1 that the scripts already had.

### Proof

- `pnpm run checks:fast --skip-nx-cache` passes. nextest ran 1,095 tests before and after, and Vitest 270 before and 279 after. Every earlier Vitest test passes under the same name.
- With the scripts of `main`, 6 of the 9 new tests fail with jq 1.8.2 and 8 fail with jq 1.6. The two empty-body tests fail there only with jq 1.6. The ninth covers a missing or `null` `dist-tags`, which stays accepted.
- All 279 Vitest tests pass with jq 1.8.2 and with jq 1.6. The CI jobs that run them use `ubuntu-22.04`, which has jq 1.6.
- ShellCheck 0.11.0 reports nothing in the two scripts.
- `verification-changes` and `test-changes` report only their `complete` row.

### Ruled out

- Refusing every last line without a newline. It would refuse a record whose content is whole.
- Refusing `"dist-tags": null`. It works today and means no tags.
