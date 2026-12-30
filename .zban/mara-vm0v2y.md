---
title: Release 0.4.1-rc.6
status: in-progress
type: task
priority: high
created_at: 2026-12-30T23:12:22Z
---

Publish `0.4.1-rc.6` to npm under `next` with the [release workflow](../docs/distribution.mara.md#release-workflow) so downstream projects (`dev`, `zban`, `bor`, and others) receive the Blood 0.0.28 built-in grammar and Blood 0.0.28 test report support merged through #492 (`31e7eae8`). The maintainer requested this prerelease on 2026-12-31.

- [x] Bump workspace version to `0.4.1-rc.6` with `dev release apply --pre rc`
- [x] Measure wall time on `omahawk` and record commit SHA and results
- [ ] Pass `dev checks`, independent review, and post-merge CI on `main`
- [ ] Pass `release.yml` dry run on the release commit on `main`
- [ ] Maintainer dispatches live `release.yml` (`dry_run=false`) and approves the `release` environment

## Wall-time measurements on omahawk

Measured on `omahawk` (`Linux`, CPUs 0-7 on L3 cache 0, 96 MiB `98304K`, `hyperfine 2.0.0`, `dev exec --exclusive`) against the `0.4.1-rc.6` candidate tree based on `main` commit `31e7eae8512d72d9f7d2228bf966fdad396f4532` (differs from the merged release commit only in `.zban/mara-vm0v2y.md`):

- Command: `dev exec --exclusive mise x hyperfine@2.0.0 -- taskset -c 0-7 cargo test --release --package mara --test performance -- --ignored reference_budgets --nocapture`
- Result: `ok. 1 passed; 0 failed` (15.86 s)
- `cold` (16x, <= 200 ms): median `60.398471ms`, range `59.344383ms..60.894451ms`
- `warm` (16x, <= 20 ms): median `1.429308ms`, range `1.254059ms..1.604127ms`
- `validate` (16x, <= 1 s): median `148.438457ms`, range `147.404779ms..149.207106ms`
- `edit` (16x, <= 20 ms): median `17.579467ms`, range `13.637302ms..17.729456ms`
- `edit 64x`: median `54.397109ms`, range `52.751871ms..55.957118ms`
- `during validation` (16x, <= 20 ms): median `1.785747ms`, range `1.649198ms..1.905448ms`
