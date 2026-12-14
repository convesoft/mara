---
title: Make clean Soufflé builds work with the documented Flex prerequisite
status: in-progress
type: bug
discovered_from: mara-zeecxe
created_at: 2026-12-14T14:16:42Z
---

A clean cargo-workspace:souffle-wasm build with Flex 2.7.9 fails at src/parser/SrcLocation.h:29. The generated scanner declares YY_BUFFER_STATE as yy_c_buffer_state*, while Soufflé 2.5 expects yy_buffer_state*. The same conflict affected native builds in mara-6kmtxe and mara-nr89es. Flex 2.6.4 avoids it.

- [ ] Make the Flex prerequisite in docs/distribution.mara.md#build-soufflé reproducible for both builds under ADR-SOUFFLE-AS-PROCESS. If the installed version is unsupported, report how to select a working one.
- [ ] Check both builds without reusable outputs and run their smoke checks.
