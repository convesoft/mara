---
title: Turn on clippy::redundant_clone for the workspace
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:47:10Z
---

A clone of a value that is never used again cannot enter the Rust code, because the `lint` target fails on it.

A full audit found clones left at the last use of a value. `clippy::redundant_clone` finds them, but it is in Clippy's `nursery` group and is off by default. No crate inherits workspace lints today.

Implements ADR-REDUNDANT-CLONE-LINT.

- [ ] Record the decision.
- [ ] Turn the lint on for every crate with code, and lint the `wasm32` build as well.
- [ ] Remove the reported clones and change nothing else.
- [ ] Prove that `lint` fails on a new redundant clone.
