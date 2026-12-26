---
title: Reject a malformed registry answer or checksum record in the release scripts
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T13:28:23Z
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

- [ ] `npm-registry.sh` takes a body only when it holds exactly one JSON document, with jq 1.6 and with later versions (f6).
- [ ] `npm-registry.sh` rejects `"dist-tags": false`. A missing or `null` field still means no tags (f7).
- [ ] `release-tarballs.sh collect` reads a last record line without a newline (f9).

## Out of scope

`build-ci-02/f6` and `build-ci-02/f7` are deferred. The text of each Soufflé build script is part of the key of the Soufflé cache, so an edit forces a rebuild on every machine and in CI.
