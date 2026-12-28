---
title: Link the native dependencies at the Linux glibc floor
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:01Z
---

Pin and verify the native input archives for tree-sitter, Wasmtime and the audited C transport libraries. Build on target sysroots for x64 and arm64 with generic CPUs, static libgcc and BLOOD_NO_RELR=1. Keep test integrations separate from permission to ship.

Mara items: ADR-PORT-BASELINE, ADR-PORT-GRAMMARS, ADR-PORT-LIBRARIES, REQ-RUN-WITHOUT-TOOLCHAIN.

Check in disposable projects. Run the combined real-library trial on Ubuntu 22.04. Inspect machine, interpreter, every ELF dependency, symbol versions, DT_RELR and GLIBC_ABI_DT_RELR. Reject the RELR and newer-host controls. Record TLS audit scope separately. BLAKE3 uses the standard library of the pinned Blood compiler. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-TARGETS. Native dependencies must load on Ubuntu 22.04. A GLIBC_2.34 maximum alone missed a required relocation tag.
