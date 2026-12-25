---
title: Set the scanner version to 4, one step from the last stable release
status: done
type: task
priority: high
tags:
  - indexing
  - audit
parent: mara-yp4pek
created_at: 2026-12-24T08:30:38Z
closed_at: 2026-12-25T09:36:54Z
---

Goal: `SCANNER_VERSION` is one more than in the last stable release, and the code says when it rises.

Context: the maintainer decided on 2026-12-24 that the version rises once between two stable releases, and that the numbers since `v0.4.0` are rolled back to fit.
- `SCANNER_VERSION` (`crates/mara-engine/src/code.rs`) is 3 in `v0.4.0`, the last stable release. The prereleases `v0.4.1-rc.1` and `v0.4.1-rc.2` hold 5 and 6. `6721d25` holds 11, after eight merges since `v0.4.0` that each raised it.
- Only equality reads it. It is part of the language key and of the marker key (`code.rs` near 57 and 72), which a session keeps in memory (`crates/mara/src/inputs.rs`), and of the scan hash as `code_scanner`, beside the release as `mara` (`crates/mara-engine/src/scan.rs` near 88). Nothing orders two versions, and nothing writes a key with it to disk.
- A daemon serves only the executable with its own version, path, size and modification time (`crates/mara/src/daemon.rs` near 43).
- So a number can be used again, as 4 now and 5 and 6 later. No key with it outlives its process. The scan hash first covers it in `9b4ca41`, after `v0.4.1-rc.2` and with 11, so no release has exported a `code_scanner`.
- No other version constant needs it. Since `v0.4.0`, `mara.dl` rose once, from 1 to 2, and the parser, the code layer, reads, evaluation and the snapshot did not change.

What the rule gives up: after its one rise, a change to what the scan gives leaves the version as it is. Two builds of `main` between releases then report the same `mara` and `code_scanner`, and so do a build of `main` and the published prerelease whose name it has. A baseline of one passes for the other until the next release. ADR-SCAN-HASH already asks for a new baseline with each release.

Do this before the next stable release. If one holds a higher number first, that number is the base, and this issue is cancelled.

- [x] `SCANNER_VERSION` is 4
- [x] The comment at the constant says that a change to what the scan gives raises the version only while it still equals that of the last stable release
- [x] A decision beside ADR-SCAN-HASH in `docs/comparison.mara.md` records the rule and what it gives up
- [x] AGENTS.md names the rule under Repo invariants & sharp edges

Relates to ADR-SCAN-HASH in `docs/comparison.mara.md`.

## Summary of Changes

- `SCANNER_VERSION` goes from 11 to 4, and its comment says when it rises.
- ADR-SCANNER-VERSION in `docs/comparison.mara.md` records the rule and what it gives up. It has no `Enforcement`, because no check compares the constant with the last stable release.
- AGENTS.md names the rule in one line and links to the decision.

## Checks

- `pnpm run checks:fast`: exit 0, with 789 of 789 tests of `mara` passed and `mara project validate` valid at 0 errors.
- `git tag` and `gh release list` on 2026-12-25: `v0.4.0` is the last stable release, and its `code.rs` holds 3.
- A search of `crates/`, `packages/`, `docs/`, `scripts/` and `.github/` found no test, fixture or snapshot with the old number. The keys that contain the version stay in the memory of a session.

## Ruled out

- A check that enforces the rule. The issue does not ask for one.
- A change to ADR-SCAN-HASH. Its request for a new baseline with each release still holds.

## Review of the first head

The review found that the context above is wrong in one point: a key with the version does outlive its process, inside the page cursor of a result that reads code, such as `project validate`. A build that uses a number again can resume such a cursor of an older build that scanned differently. ADR-SCANNER-VERSION now records this cost, and the version stays 4 as the maintainer decided. Ruled out: a build identity in each cursor, because only a caller that changes the build between two pages is affected.
