---
title: Run the full Linux sandbox and executable checks on both architectures
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-dg1fdv
  - mara-f6r7jf
created_at: 2026-12-28T16:35:09Z
---

Run the actual Blood build and full confinement checks on Linux x64 and arm64 in CI, with compatible glibc and exact dependency pins. Do not remove any Rust job. Keep native architecture and emulator evidence distinct.

Mara items: ADR-PORT-SANDBOX, ADR-SANDBOX-REQUIRED, ADR-SOUFFLE-SANDBOX, ADR-CI-CHECKS, REQ-RUN-WITHOUT-TOOLCHAIN.

Check in disposable projects. Verify real binaries, refused setup paths, actual confinement, cancellation, loader dependencies and CPU baseline on both targets. Run CI selection tests and confirm neither required architecture can silently skip. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
