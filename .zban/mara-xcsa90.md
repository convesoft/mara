---
title: Supply the browser workspace module from Blood
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-e4t4aa
created_at: 2026-12-28T16:35:09Z
---

Build the same published browser ABI for wasm32 with the shared engine, in-memory workspace, immediate stamp settlement, grammar and rule rounds, allocator and release ownership. Preserve the JavaScript API and no unrequested imports.

Mara items: ADR-PORT-HOSTS, REQ-BROWSER-LOCAL-WORKSPACE, ADR-RAW-WASM-MODULE, ADR-BROWSER-EVALUATION-PASSES, REQ-SAME-RESULT-ON-EVERY-HOST, ADR-MEMORY-FILESYSTEM.

Check in disposable projects. Run hosts with all three Blood paths, browser and npm tests, import/export checks, work counters, interrupted rounds, memory and parity fixtures. Record dev benchmark browser. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-ABI. Test the clock and random imports from the actual browser worker separately from the pure engine import check. Supply standard C headers and memory primitives without disabling safety checks.

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Keep legacy project detection, refusal without changes and accurate guidance to the Rust command. Do not expose a Blood conversion command, tool or API, or call Rust from Blood. Run the shared assertions and record conversion evidence separately under mara-7j7vjx.

Run the host checks of mara-7j7vjx on the Blood browser module, including client typing, Chromium parity and unavailable operations. Require every shared assertion that also mentions conversion. Retain all original checks on Rust.

The engine's file snapshot accepts a path with a NUL character and a file below another file, as Rust's engine does. Refuse both in the browser host before it makes the snapshot, with the messages of `Workspace::new` and `checked` in `crates/mara/src/cli/workspace.rs`.
