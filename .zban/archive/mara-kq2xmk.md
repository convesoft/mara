---
title: Build and CI scripts carry no stale comment or needless JSON round trip
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:10:09Z
closed_at: 2026-12-25T18:14:42Z
---

An audit of the repository at `11355cbd` found three stale comments and one needless conversion in the build and CI scripts. This applies the ones that still hold. Every script and workflow does what it did before.

- [x] The header of `.github/actions/host-prerequisites/action.yml` no longer says that the action runs after the Cargo cache is restored. `coverage.yml` runs it before it restores any build, and the nightly run restores none (build-ci-01/f1).
- [x] The header of `.github/scripts/npm-registry.sh` says five tries, as the loop and `packages/mara-npm/tests/registry.test.ts` do, not five retries (build-ci-01/f5).
- [x] `.github/scripts/release-prepare.sh` writes the JSON of `releasePackages` as it is. `JSON.stringify` already prints it on one line (build-ci-01/f8).

The fourth finding, the comment on the warm build in `scripts/refresh-coverage-baseline.sh` (build-ci-02/f10), was already fixed by pull request #314.

The audit also reported bugs in `npm-registry.sh`: a 404 with two JSON documents reads as absence, and `"dist-tags": false` reads as no dist-tags. This changes neither.

## Summary of Changes

Two headers are corrected, and `release-prepare.sh` no longer passes its JSON through `jq -c`. The checks ran on the edits at `003f3f8a`. The CI changes that `main` got since, up to `2a419e92`, touch none of the three files. No Mara item changed. No approach was ruled out.

- `pnpm run checks:fast --skip-nx-cache` exits 0 with 779, 287 and 214 tests, as many as before the edits.
- `verification-changes` and `test-changes` against `003f3f8a` return only their `complete` row.
- The output of `JSON.stringify(releasePackages("0.4.1-rc.3"))` and of `jq -c .` on it are the same bytes.
- Before the edits, `library_timing` failed once on a laptop with 4 cores: the event loop waited 213 ms, and the limit is 200 ms. In the run after the edits the longest wait was 15 ms. The cause was not established.
