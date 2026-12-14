---
title: Program bytes are shared and hashed once, and a relation's JSON is built when it is needed
status: done
type: task
parent: mara-qzp1gd
created_at: 2026-11-20T20:22:51Z
closed_at: 2026-12-14T11:21:28Z
---

Goal: a request neither copies nor hashes a rule program's contents again, and a relation does not hold its rows twice.

Context: Found by the maintainer's code audit of 2026-11-20 (at `a5f8ec0`, then `a5f8ec0..c6a9706`), filed at the maintainer's request. Locations were checked at `c6a9706`. Items: `docs/engine.mara.md#project-inputs`, `docs/rules/index.mara.md#fact-bridge`, `docs/performance.mara.md#measure-work-and-scaling`.

- [x] `crates/mara/src/inputs.rs`: `State.programs` holds `Arc<Vec<u8>>`, and `Generation.programs` clones the bytes into a `BTreeMap<String, Vec<u8>>` for every request. Share the `Arc`
- [x] `crates/mara/src/cli/validate.rs:74-75`, `input_keys`: every program file's contents are hashed again with `Hash::of_bytes`, although the inputs already track each program file's hash. Use the tracked hash (the work-count rows for hashes change accordingly; update `docs/performance.mara.md#measure-work-and-scaling` and the tests)
- [x] `crates/mara-engine/src/facts.rs:76`: `Relation` stores its `rows` and, eagerly, the same rows as `json: String`, also for a relation that never goes to Soufflé. Build the JSON on demand, with the engine still free of I/O and building for `wasm32`

Done when the three are done and the local checks pass.

See REQ-WORK-FOLLOWS-CHANGE, ADR-GENERIC-FACT-BRIDGE, REQ-SAME-RESULT-ON-EVERY-HOST.


## Summary of Changes

- Shared rule files and their tracked hashes through input generations, admission, validation and evaluation. The cold fixture reads and hashes four files, the warm request zero and an edit to one include one. The prior generation retains its text.
- Deferred relation JSON until a host needs it. Key construction leaves the cache empty, and repeated reads reuse the first rendering.
- Compared 96c7c3d and the change on the same disposable project. Validation, grounding, the requirement-enforced report and work counts matched byte for byte. Three pages reproduced the full result and changing the program invalidated the cursor. Both builds reported 270 file reads and hashes because the former validation rehash was outside the counters.
- Passed project fix, schema validate, project validate, zban check, pnpm run checks:fast and pnpm run checks, including host parity, wasm32 and all 32 selected release performance tests. The enforcement map has no accepted proof gaps.

## Decisions made

- Share validated UTF-8 text and retain invalid bytes for admission diagnostics. Borrow unchanged text when preparing private files and allocate only for include rewrites.
- Keep file hash counts tied to input reads. Reuse those hashes in both validation and evaluation.
- Key evaluations by file hashes and typed, length-delimited rows. Version 2 invalidates older evaluation keys, so a client may need to restart pagination after upgrading.
- Cache JSON once per relation on first use and compare relations by name and rows independently of rendering.
