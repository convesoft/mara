---
title: Build a pinned Blood workspace beside Rust
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
created_at: 2026-12-28T16:33:01Z
---

Add the Blood 0.0.25 workspace below blood/, a pure engine package, separate native test and release roots, frozen dependencies and a per-checkout store. Carry Mara's version from the shared source. Use zban's scripts/blood as a reference. Keep Rust the default and avoid a fallback to it.

Mara items: ADR-PORT-BASELINE, ADR-PORT-HOOKS, ADR-PORT-CHECKS, ADR-DEV-COMMANDS, REQ-RUN-WITHOUT-TOOLCHAIN.

Check in disposable projects. Compile from empty and warm stores. Repeat ordinary pure tests to prove caching. Verify the artifact version and that the release omits the test hook names. Run both Rust and Blood builds. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-ENGINE and ADR-PORT-TARGETS. Check a locked dependency and a clean source mutation as well as the version string.
