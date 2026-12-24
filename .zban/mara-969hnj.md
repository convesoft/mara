---
title: Upgrade nx-rust to 1.0.0-rc.6 and refresh the coverage baseline incrementally
status: in-progress
type: task
discovered_from: mara-m69fdh
created_at: 2026-12-24T19:36:07Z
---

Goal: Mara uses `@convesoft/nx-rust` 1.0.0-rc.6, and `scripts/refresh-coverage-baseline.sh` re-collects only what changed where that is safe.

Context: rc.6 holds "keep the coverage baseline when cargo-affected stores nothing" (convesoft/nx-rust#169, nxr-e3ae3s), reported from mara-m69fdh. With rc.5 a collection without `--fullCollect` after a commit that changes no Rust code failed and nx-rust dropped the baseline's record, so the script collects in full: 235 s with 8 test threads.

- [ ] Upgrade and run the checks
- [ ] Measure a collection without `--fullCollect` after a commit with no Rust change, and after one with a Rust edit
- [ ] If it holds, let the script refresh incrementally, and update its staleness check and `docs/distribution.mara.md`
