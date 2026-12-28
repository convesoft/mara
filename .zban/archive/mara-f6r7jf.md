---
title: Link the native dependencies at the Linux glibc floor
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:01Z
closed_at: 2026-12-28T20:33:12Z
---

Pin and verify the native input archives for tree-sitter, Wasmtime and the audited C transport libraries. Build on target sysroots for x64 and arm64 with generic CPUs, static libgcc and BLOOD_NO_RELR=1. Keep test integrations separate from permission to ship.

Mara items: ADR-PORT-BASELINE, ADR-PORT-GRAMMARS, ADR-PORT-LIBRARIES, REQ-RUN-WITHOUT-TOOLCHAIN.

Check in disposable projects. Run the combined real-library trial on Ubuntu 22.04. Inspect machine, interpreter, every ELF dependency, symbol versions, DT_RELR and GLIBC_ABI_DT_RELR. Reject the RELR and newer-host controls. Record TLS audit scope separately. BLAKE3 uses the standard library of the pinned Blood compiler. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-TARGETS. Native dependencies must load on Ubuntu 22.04. A GLIBC_2.34 maximum alone missed a required relocation tag.

**Proof** In a disposable copy at eb91f398 with this change, `dev verify native` passed 49 of 49 checks, `dev verify blood` 99 of 99, and `dev checks` 1,110 nextest and 220 Vitest cases. Both targets, built at once from an empty download cache with a second x64 build beside them, gave the same libraries and license texts as an earlier build.

**Controls** Programs with relative relocations, for a newer glibc and for a newer CPU are refused or stop in the stock Ubuntu 22.04. A damaged download, another checksum, another compiler and another crate stop the build. A build killed with SIGKILL, with and without the processes it started, left no compiler, and the next build gave the same files as a clean one.

**Repair** A failed or interrupted rebuild used to leave `bin/clang` of the previous build beside changed libraries, so a Blood build could link them. The compiler now appears only when every part is built. With the previous script the same refusal left it in place.

**Ruled out** Judging a program by its highest numbered symbol version, which misses `GLIBC_ABI_DT_RELR`.

**Remaining** arm64 ran under QEMU, not on an arm64 kernel. No audit covers the exact versions of curl and OpenSSL. The choice of root certificates belongs to mara-19zxmv. Packing the license texts belongs to whoever packs the Blood program.
