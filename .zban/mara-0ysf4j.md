---
title: Validate project and item contents with Rust-equivalent diagnostics
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-k9aje2
  - mara-04hxvy
created_at: 2026-12-28T16:34:12Z
---

Validate typed attributes, relation targets, IDs, anchors, duplicates, cycles and global versus local diagnostics in the engine. Preserve line attribution, severity, unavailable checks and ordering.

Mara items: REQ-VALIDITY-COVERS-WHOLE-PROJECT, REQ-REPORT-EVERY-PROBLEM, REQ-INVALID-ROWS-REPORTED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-WORK-FOLLOWS-CHANGE.

Check in disposable projects. Compare all seeded invalid projects, item checks and schema diagnostics, reference cases and internal validation tests. Check repeated validation and doubling work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Digests (from mara-4q8znw)

`validation_key(request, inputs, located)` in `blood/engine/digest.blood` is the key of a result. Its callers in `crates/mara/src/cli/validate.rs` pass:

- `request`: `project validate` with the normalized paths, sorted by their bytes and each once. `item validate` with the reference as given. `schema validate` alone.
- `inputs` of the first two: the snapshot key, the digest of the declared program files, the key of each evaluation in order, and last the code links key, which is absent when `item validate` read no code. `schema validate` passes the configuration hash and the schema hash.
- The digest of the program files has no kind, number or length: for each file in the byte order of the paths, the 32 bytes of the hash of its path and the 32 bytes of the hash of its contents. `KeyHasher.unnamed()` with `digest` gives this stream, also for no files.
- `located`: `project validate` the project's diagnostics, the outdated pins, the inventory's and those of the invariants. `item validate` the diagnostics at `.mara/config.toml`, those of the invariants and the problems of reading code. `schema validate` the project's diagnostics. Messages do not count.

The rule of the program files is read from the source and not compared with Rust, whose function is private to the executable.
