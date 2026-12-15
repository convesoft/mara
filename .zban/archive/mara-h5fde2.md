---
title: Licence notices for C/C++ runtimes in bundled Soufflé (Emscripten musl/libc++ and static libstdc++)
status: done
type: task
tags:
  - maintainer
  - question
related:
  - mara-9a1zjp
discovered_from: mara-865a2e
created_at: 2026-11-25T18:30:35Z
closed_at: 2026-12-15T16:31:53Z
---

Goal: decide whether `THIRD-PARTY-LICENSES` should also include notices for Emscripten's C/C++ runtime (musl, libc++) in `souffle.wasm`/`souffle.js` and static `libstdc++` in native `bin/souffle`.

Context: `mara-865a2e` generates `THIRD-PARTY-LICENSES` for all Rust crates compiled into `mara.wasm` (in `@convesoft/mara`) and into `mara` + `mara-node` (in the Linux native packages), matching `docs/distribution.mara.md#packages` and `mara-6qcfn5`. `souffle.wasm`/`souffle.js` also embed Emscripten's runtime (musl/libc++), and native `bin/souffle` links static `libstdc++`, neither of which currently has a separate notice beyond `LICENSE-SOUFFLE` (UPL-1.0).

Options:
- [x] The orchestrator chose option 1 under delegated technical authority. Require runtime and bundled third-party notices before stable 0.4.0. The provisional rc.2 scope applied only to that candidate.
- **Rejected** Keep `THIRD-PARTY-LICENSES` scoped to Rust crates and `LICENSE-SOUFFLE` only.

See ADR-ONE-MAIN-PACKAGE.

## Decisions made

- Preserve the root `LICENSE-SOUFFLE` byte for byte. Keep the existing npm licence expression and every Rust credit. Append separate sections to `THIRD-PARTY-LICENSES` using exact vendored texts with provenance. This works with existing Soufflé builds and adds no SDK or network requirement at pack time.
- The Rust-only option omits the runtimes. Adding just the runtimes would still omit Soufflé contributors, utility headers and profiler libraries. Include their notices in all three packages, Emscripten notices in the dispatcher and static GCC runtime notices in both Linux packages. This conservative inventory makes no claim about which bytes survive linking or legal sufficiency.

## Evidence

- At 3c5b1e8 both build scripts pin Soufflé 2.5 to SHA-256 `5d009ad6c74ccec10207d865c059716afac625759bff7c8070e529bd80385067`. The archive matches. The packer copies the root licence (Oracle 2016). The orchestrator found the same file in both the x64 and dispatcher tarballs from PR #144, with no separate JSON11, tinyformat or span credits. The additional UPL text credits The Souffle Developers too.
- Under `src/include/souffle/`, `io/WriteStreamJSON.h`, `provenance/ExplainProvenance.h` and `RecordTable.h` include the three utility headers. The span header adds a credit absent from its licence file. `src/MainDriver.cpp` reaches the Chartist, tooltip and Tablesort headers through `profile/Tui.h` and `profile/HtmlGenerator.h`.
- The six Emscripten texts listed in mara-wd0d3x match SDK 6.0.12. Its runtime sources include separate notices in dlmalloc and musl. The native build sets `-static-libstdc++ -static-libgcc`. Those flags alone do not identify the release compiler.

## Summary of Changes

Filed mara-wd0d3x and made it a direct blocker of mara-chjvk9 before closing this question. Checked the pinned sources, upstream reference texts, Mara validation and release dependencies. Packaging and durable documentation belong to the implementation PR. Staged verification remains in mara-a4m588. This decision grants no waiver or publication approval.
