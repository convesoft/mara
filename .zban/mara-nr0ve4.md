---
title: Sort Rust notices by code point and reject unused coverage across package targets
status: draft
type: task
priority: deferred
tags:
  - deferred
related:
  - mara-6qcfn5
created_at: 2026-12-15T15:17:12Z
---

Keep Rust notices reproducible and the coverage tables current in `packages/mara-npm/scripts/third-party-licenses.mjs`. This is the deferred work from mara-2hz18f under ADR-ONE-MAIN-PACKAGE and REQ-RUN-WITHOUT-TOOLCHAIN.

- [ ] Compare crate names and then versions by Unicode code point. Check that the inventory, attribution lists and distinct text order are byte-identical across locales using names that sort differently under locale collation.
- [ ] Count a fallback only when it supplies files. Fail packaging and name each unused mapping in `licenceFilesOf` and each unused crate in `keptLicences` after combining usage across all applicable locked graphs. Today these are `mara` plus `mara-node` for Linux x64 and arm64 GNU and `mara-wasm` for wasm32-unknown-unknown.
- [ ] Test an entry used on just one target, a stale entry alongside a used one in the same table or vendored group, and a crate that gains its own licence. Preserve per-target failure on missing coverage.
