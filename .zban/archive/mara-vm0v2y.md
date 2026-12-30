---
title: Release 0.4.1-rc.6
status: done
type: task
priority: high
created_at: 2026-12-30T23:12:22Z
closed_at: 2026-12-30T23:44:20Z
---

Publish `0.4.1-rc.6` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow) so downstream projects (`dev`, `zban`, `bor`, and others) receive the Blood 0.0.28 built-in grammar and Blood 0.0.28 test report support merged through #492 (`31e7eae8`). The maintainer requested this prerelease on 2026-12-31.

- [x] Bump workspace version to `0.4.1-rc.6` with `dev release apply --pre rc`
- [x] Measure wall time on `omahawk` and record commit SHA and results
- [x] Pass `dev checks`, independent review, and post-merge CI on `main`
- [x] Pass `release.yml` dry run on the release commit on `main`
- [x] Maintainer dispatches live `release.yml` (`dry_run=false`) and approves the `release` environment

## Wall-time measurements on omahawk

Measured on `omahawk` (`Linux`, CPUs 0-7 on L3 cache 0, 96 MiB `98304K`, `hyperfine 2.0.0`, `dev exec --exclusive`) against the `0.4.1-rc.6` candidate commit `4123e8c26e59e760cff6d7695cb6f21e3310f368` (differs from the merged release commit only in `.zban/mara-vm0v2y.md`):

- Command: `dev exec --exclusive mise x hyperfine@2.0.0 -- taskset -c 0-7 cargo test --release --package mara --test performance -- --ignored reference_budgets --nocapture`
- Result: `ok. 1 passed; 0 failed` (15.86 s)
- `cold` (16x, <= 200 ms): median `60.398471ms`, range `59.344383ms..60.894451ms`
- `warm` (16x, <= 20 ms): median `1.429308ms`, range `1.254059ms..1.604127ms`
- `validate` (16x, <= 1 s): median `148.438457ms`, range `147.404779ms..149.207106ms`
- `edit` (16x, <= 20 ms): median `17.579467ms`, range `13.637302ms..17.729456ms`
- `edit 64x`: median `54.397109ms`, range `52.751871ms..55.957118ms`
- `during validation` (16x, <= 20 ms): median `1.785747ms`, range `1.649198ms..1.905448ms`

## Summary of Changes

Published `@convesoft/mara@0.4.1-rc.6`, `@convesoft/mara-linux-x64-gnu@0.4.1-rc.6`, and `@convesoft/mara-linux-arm64-gnu@0.4.1-rc.6` to npm under the `next` dist-tag (`latest` remains `0.4.0`), tagged `v0.4.1-rc.6` at `fa62b8ea5fcc72bc7563a65435b9fdb216e35e57`, and published the GitHub prerelease with all four assets (`convesoft-mara-0.4.1-rc.6.tgz`, `convesoft-mara-linux-x64-gnu-0.4.1-rc.6.tgz`, `convesoft-mara-linux-arm64-gnu-0.4.1-rc.6.tgz`, `SHA256SUMS`).

### Proof

- Version bump PR: #493 (`chore: set the version to 0.4.1-rc.6`), merged to `main` as `fa62b8ea5fcc72bc7563a65435b9fdb216e35e57`.
- Post-merge `CI` on `fa62b8ea`: run `52860840042` (`success`).
- Post-merge `Blood launcher` on `fa62b8ea`: run `52860839992` (`success`).
- `Release` dry run (`dry_run=true`) on `fa62b8ea`: run `52860970175` (`success`; `Prepare`, `Pack dispatcher`, `Build` x64/arm64, `Grammar catalog`, `Verify install` x64/arm64, `Dry run`).
- `Release` live run (`dry_run=false`) on `fa62b8ea`: run `52862726028` (`success`; reused verified tarballs from `52860970175`, approved `release` deployment `8972250584` per maintainer authorization, `Publish` and `Registry check` x64/arm64 passed).
- npm & GitHub verification: `npm view @convesoft/mara@0.4.1-rc.6 version` -> `0.4.1-rc.6`; `npm view @convesoft/mara-linux-x64-gnu@0.4.1-rc.6 version` -> `0.4.1-rc.6`; `npm view @convesoft/mara-linux-arm64-gnu@0.4.1-rc.6 version` -> `0.4.1-rc.6`; `npm dist-tag ls @convesoft/mara` -> `next: 0.4.1-rc.6`, `latest: 0.4.0`; `npx --yes --ignore-scripts @convesoft/mara@0.4.1-rc.6 --version` -> `mara 0.4.1-rc.6`; `gh release view v0.4.1-rc.6` -> prerelease with 4 assets at `fa62b8ea5fcc72bc7563a65435b9fdb216e35e57`.
- Approaches ruled out: closing `mara-vm0v2y` before live publication was deferred so `main` stayed on `fa62b8ea5fcc72bc7563a65435b9fdb216e35e57` and live `release.yml` reused the verified dry-run artifacts without rebuilding.
