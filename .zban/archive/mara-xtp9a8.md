---
title: Make clean Soufflé builds work with the documented Flex prerequisite
status: done
type: bug
discovered_from: mara-zeecxe
created_at: 2026-12-14T14:16:42Z
closed_at: 2026-12-14T15:59:11Z
---

A clean cargo-workspace:souffle-wasm build with Flex 2.7.9 fails at src/parser/SrcLocation.h:29. The generated scanner declares YY_BUFFER_STATE as yy_c_buffer_state*, while Soufflé 2.5 expects yy_buffer_state*. The same conflict affected native builds in mara-6kmtxe and mara-nr89es. Flex 2.6.4 avoids it.

- [x] Make the Flex prerequisite in docs/distribution.mara.md#build-soufflé reproducible for both builds under ADR-SOUFFLE-AS-PROCESS. If the installed version is unsupported, report how to select a working one.
- [x] Check both builds without reusable outputs and run their smoke checks.
- [x] Reuse the WebAssembly module only when its patch checksum matches and its smoke run passes. Keep the checksum out of packages and preserve installed outputs if the rebuild fails.

## Decisions made

- Pin Flex 2.6.4 for both source builds under ADR-SOUFFLE-AS-PROCESS. Pass the executable selected by PATH to CMake. A private install lets developers keep the system version.
- Require the current patch SHA-256 and a passing smoke run for WebAssembly reuse. An old interpreter can pass Node smoke and fail in Chromium. Publish the local checksum after installing both files. The browser copy and npm file lists exclude it.

## Proof

- Reproduced the conflicting YY_BUFFER_STATE declarations in the Soufflé 2.5 scanner with Flex 2.7.9. Both scripts diagnosed missing Flex and 2.7.9 before downloading sources.
- Built both targets from empty output directories with private Flex 2.6.4 and Emscripten 6.0.12. Native linkage and smoke passed. The WebAssembly smoke checked rows, the write limit and the conversion fault at wrapper.dl line 4.
- Reused the native binary with Flex 2.7.9. Missing and mismatched patch checksums reached the prerequisites and left installed files intact on failure. Rebuilt the unstamped module from source. A match reused it without Flex or emsdk. Corrupting a copy with a matching checksum still triggered the smoke failure and rebuild.
- Passed pnpm run checks:fast and pnpm run checks, including Chromium parity and 33 release performance tests. Mara project fix, schema and project validation, enforcement inspection and zban check passed. REQ-SAME-RESULT-ON-EVERY-HOST has seven verification links.
