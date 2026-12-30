---
title: Upgrade Mara's Blood port and language support from 0.0.25 to 0.0.28
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
created_at: 2026-12-30T22:24:23Z
---

**Outcome.** Upgrade Mara's Blood port and Blood language support from Blood 0.0.25 to official upstream 0.0.28 while preserving the Rust reference, all accepted behavioral contracts, and the Blood engine's no-host-access guarantee. Identify any compatibility problems that would affect `dev`, `zban`, or `bor` migrating independently to Blood 0.0.28.

Mara items: ADR-PORT-BASELINE, ADR-PORT-ENGINE, ADR-PORT-WORKSPACE, ADR-PORT-GRAPH, ADR-PORT-LIBRARIES, ADR-PORT-SPANS, ADR-PORT-CALLS, ADR-BLOOD-GRAMMAR, ADR-BLOOD-JSON-REPORT.

- [ ] Review upstream Blood 0.0.26, 0.0.27, and 0.0.28 release notes, migrations, grammar, stdlib, and test JSON report changes
- [ ] Audit `std` changes against ADR-PORT-ENGINE and update `reference/blood-engine.mjs` REVIEWED version and lists
- [ ] Update compiler pin (`blood/workspace.blood`, `blood/package.lock`, CI pins/checksums, wrappers, docs)
- [ ] Update Blood tree-sitter grammar, queries, fixtures, and catalog pin, plus test report reader (preserving 0.0.25 compatibility where practical and verifying missing/skipped/failed negative controls)
- [ ] Migrate `blood/` workspace packages and reference scripts to pass under Blood 0.0.28 without weakening checks
- [ ] Assess compatibility issues for `dev`, `zban`, and `bor`
- [ ] Run `dev checks`, `dev blood check`, `dev blood test`, `dev blood build`, `dev blood release`, `dev verify blood`, `dev verify engine`, relevant reference suites, and `govern-verification` checks
- [ ] Complete independent review, PR, squash auto-merge, post-merge CI, and coverage baseline refresh
