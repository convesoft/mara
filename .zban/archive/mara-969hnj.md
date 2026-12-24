---
title: Upgrade nx-rust to 1.0.0-rc.6 and check whether the coverage baseline can refresh incrementally
status: done
type: task
discovered_from: mara-m69fdh
created_at: 2026-12-24T19:36:07Z
closed_at: 2026-12-24T19:54:06Z
---

Goal: Mara uses `@convesoft/nx-rust` 1.0.0-rc.6, and it is known whether `scripts/refresh-coverage-baseline.sh` can re-collect only what changed.

Context: rc.6 holds "keep the coverage baseline when cargo-affected stores nothing" (convesoft/nx-rust#169, nxr-e3ae3s), reported from mara-m69fdh. With rc.5 a collection without `--fullCollect` after a commit that changes no Rust code failed and nx-rust dropped the baseline's record, so the script collects in full: 235 s with 8 test threads.

- [x] Upgrade and run the checks
- [x] Measure a collection without `--fullCollect` after a commit with no Rust change
- [x] Decide from that whether the script refreshes incrementally: it does not yet

## Summary of Changes

- `package.json`, `pnpm-lock.yaml` and `pnpm-workspace.yaml` name `@convesoft/nx-rust` 1.0.0-rc.6. pnpm refused the install while the lockfile still named rc.5 without its allowance, so the lockfile was resolved with both versions allowed and the allowance for rc.5 removed afterwards; `pnpm install --frozen-lockfile` passes.
- The refresh script still collects in full; its comment names rc.6.

Measured on 2026-12-24 with rc.6 and cargo-affected at c21ef98, three times: after a full collection and one empty commit, `coverage-baseline` without `--fullCollect` ran the six tests without coverage, cargo-affected refused to overwrite, and nx-rust dropped the record as with rc.5. The next affected run ran the full suites.

Cause: rc.6 restores the record only when `coverage.db` holds the same bytes as before the run. cargo-affected rewrites a time in the one row of its table `fingerprints` on each run: of 336,080,896 bytes two differed, the rows of `meta`, `test_regions` (491,728), `retired_ranges` and `fingerprint_components` were identical, and the time moved from 19:47:31 to 19:47:48. Reported to nx-rust's thread for nxr-e3ae3s. Not checked: which statement of cargo-affected writes the time.

A full collection with 8 test threads took 224 s and 203 s.

Checks: `pnpm run checks:fast` exits 0 (285 and 777 tests). `mara:test:performance`, run alone three times: one run failed in `scaling::per_row_growth_per_doubling` and two passed all 51 tests; filed as mara-swz4jr, since the upgrade changes no code under test.
