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

**Review repair** A review of 2873c16c found three defects, which are fixed at their causes. Flags of the caller, such as `CFLAGS=-march=x86-64-v3`, reached OpenSSL and curl: the script now starts again with a short list of allowed variables, and neither Cargo's nor Clang's configuration files count. Cargo trusted a changed archive in `~/.cargo/registry/`: the build now downloads each crate by the checksum of `Cargo.lock`, checks all of them before it unpacks one, and gives Cargo only what it unpacked itself. A failed image pull left the HTTPS servers of `dev verify native` open, so that it never ended: it now closes them and exits with 2.

**Repair proof** In a disposable copy, after both cold builds, `dev verify native` passed 55 of 55 checks twice, `dev verify blood` 99 of 99, and `dev checks` 1,110 nextest and 220 Vitest cases. With the scripts of 2873c16c, the same check fails `controls/settings-of-the-user` in all four libraries and `sources/recompressed-crate`, and its start with docker.io blocked was still running after a minute.

**Also ruled out** Naming the variables to unset, because the compilers and build tools read too many. Giving Cargo a home of its own that it fills itself, because each build would then need the network. Unpacking the crates inside the repository without hiding Git, because Cranelift then embeds Mara's commit, which the new control found.

**Second review repair** A review of 42bfff7a found four ways in which a damaged or moved build passed as good, and that `dev verify native` could not end on an arm64 host. The stamp of each part now holds one checksum of all that the part wrote: files, links with their targets, and permissions. No separate list exists that could lose a line. The kept answers of Cargo hold a placeholder for their directory, so a copied or moved build does not read the original checkout. Each run installs `bin/clang` anew. The relocation and newer-glibc controls build for the architecture of the host.

**Second repair proof** In a disposable copy, `dev verify native` passes 60 of 60 checks. With the scripts of 42bfff7a, exactly the five new controls fail: `lost-link`, `lost-record`, `lost-permission`, `lost-permission-of-a-part` and `moved-build`. The controls also pass on x64 when they build for arm64, with the C library of Ubuntu 24.04 in place of that of an arm64 host. No arm64 machine has run them.

**Ruled out for this repair** The absolute output path in the key of each part, because a copied or moved build would then be built again in whole. Asking Clang for relative relocations before Blood's own arguments, because Blood says the opposite later for another architecture. A wrapper with `clang` in its name, because Blood then runs the linker itself.
