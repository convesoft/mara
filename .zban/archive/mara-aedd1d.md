---
title: "The browser module's boundary: plain WebAssembly exports, or wasm-bindgen through nx-rust's wasm-build"
status: done
type: task
tags:
  - maintainer
  - question
related:
  - mara-9a1zjp
discovered_from: mara-jptfbq
created_at: 2026-11-25T11:40:26Z
closed_at: 2026-12-15T14:37:04Z
---

Goal: the maintainer confirms or overturns how the browser's WebAssembly module is built and called.

Context: mara-jptfbq compiles the `mara` library's host code for `wasm32-unknown-unknown` in the crate `mara-wasm`, which exports four plain functions; `packages/mara-browser/worker.js` passes each call as a JSON header plus file bytes (`ADR-RAW-WASM-MODULE`, docs/hosts.mara.md). The worker rejected `wasm-bindgen` through the `wasm-build` target of `@convesoft/nx-rust`, `wasm-pack` and Emscripten. A second opinion (Gemini, 2026-11-25) recommends keeping the plain boundary: it is about 100 lines on both sides, and `wasm-bindgen` needs a `wasm-bindgen-cli` binary of exactly the crate's version in every developer's environment, in CI and in the release. It found four defects in the hand-written boundary (an allocation that relied on an allocator detail, an unchecked length conversion, signed pointers in JavaScript, a caller error that stopped the workspace), which mara-jptfbq fixes, and names what would change the choice: a larger two-way surface between JavaScript and Rust in mara-xsm8w6, or the wish to use the plugin's own target here. One finding about the plugin, reported and not patched: for a `cdylib` built for `wasm32-unknown-unknown` it declares the outputs `libX.so` and `libX.dylib` and misses `X.wasm`; the crate names the module in its target table instead.

1. Keep the plain exports, hardened (recommended; provisional until answered).
2. Build the module with `wasm-bindgen` through nx-rust's `wasm-build`, and pin `wasm-bindgen-cli` beside cargo-nextest in CI and the release. Undo of option 1: one issue that replaces `crates/mara-wasm/src/lib.rs` and the framing in `worker.js`; the workspace and its tests stay.

- [x] Answered under delegated maintainer authority by technical review

Compare the four exports against the shipped browser evaluation passes in mara-xsm8w6 before deciding.

See ADR-BROWSER-EVALUATION-PASSES.

## Decisions made

- Keep option 1 under Accepted ADR-RAW-WASM-MODULE. This delegated technical review carries no personal attestation or publication approval.
- The evaluation passes in mara-xsm8w6 added messages to the existing frame. The workspace worker still uses only `mara_alloc`, `mara_call`, `mara_answer` and `mara_answer_length`. It sends each pending run to a separate Soufflé worker and returns the results in `ran` until the replay yields a final answer (ADR-BROWSER-EVALUATION-PASSES). No new callback or binding is needed. The installed nx-rust `wasm-build` executor requires a CLI matching the locked `wasm-bindgen` crate on every build host.
- A Soufflé timeout ends its worker and leaves the workspace intact. A Mara engine trap stops further calls because the in-memory files belong to that instance (ADR-MEMORY-FILESYSTEM). Generated bindings cannot recover unexported edits. Keep recovery separate in mara-p704wr.

## Summary of Changes

- Reviewed the four earlier defects in the shipped source. Rust allocates and reclaims an exact-length boxed slice, checks length conversions and bounds file ranges. JavaScript reads the exported pointers and answer length as unsigned. Clone and JSON failures reject the call with `invalid-argument` before entering the engine.
- Checked the resolved Nx build. The crate adds `target/wasm32-unknown-unknown/release/mara_wasm.wasm` to nx-rust's inferred `.so` and `.dylib` outputs. Built the dispatcher with `mara-npm:pack-dispatcher` and inspected its `./browser` entry, declarations, workers, Soufflé loader and both modules.
- In Chromium without cross-origin isolation, the unpacked package matched direct CLI validation with two program runs. After an edit, BigInt, cyclic and function arguments each failed as expected. A grounding view ran Soufflé again and returned the edited title. Export returned the changed document with its base hash (REQ-BROWSER-LOCAL-WORKSPACE).
