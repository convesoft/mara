---
title: Supply the unchanged Node API from Blood
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-mghpgq
created_at: 2026-12-28T16:35:09Z
---

Build the Node addon with the shared Blood session, the smallest needed Node-API C boundary, the existing loader and declarations, and unchanged ownership and teardown behavior. Keep the Rust addon available.

Mara items: ADR-PORT-HOSTS, REQ-NODE-LIBRARY, ADR-NAPI-RS-ADDON, ADR-NODE-NATIVE-ADDON, REQ-SAME-RESULT-ON-EVERY-HOST, ADR-NODE-VALIDATION-TIMING.

Check in disposable projects. Select the actual .node via MARA_NODE_ADDON with MARA_BIN. Run hosts, npm, timing, concurrency, type and failure tests. Verify the library and daemon interaction, cleanup, bytes and dev benchmark addon. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-ABI and ADR-PORT-CALLS. Check exported failures on the calling thread, retain cleanup ownership and prove the next independent operation succeeds.

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Keep legacy project detection, refusal without changes and accurate guidance to the Rust command. Do not expose a Blood conversion command, tool or API, or call Rust from Blood. Run the shared assertions and record conversion evidence separately under mara-7j7vjx.

Run the host checks of mara-7j7vjx on the Blood addon, including client calls, type checking, parity, availability and each shared assertion that also mentions conversion. Retain all original checks on Rust.
