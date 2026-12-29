---
title: Load and abandon the pinned WebAssembly grammars
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-4q8znw
  - mara-f6r7jf
  - mara-yfpyaf
created_at: 2026-12-28T16:34:11Z
---

Port the actual grammar loader, module checks, worker ownership, queries and timeout behavior from the prototype branch and Rust. Keep tree-sitter 0.27.2 and Wasmtime 48.0.8. Bound loads, parses and abandoned workers. Match reloads and simultaneous callers.

Mara items: ADR-PORT-GRAMMARS, ADR-GRAMMAR-WATCHDOG-THREAD, ADR-LIMIT-STOPS-NOT-CRASHES, REQ-TEST-DECLARATIONS, REQ-CODE-MARKER-LINKS.

Check in disposable projects. Compare all 13 grammars, corpus and malformed inputs, missing and changed pins, shared timeouts, concurrent queries, delayed completion and recovery. Confirm controlled failures stay isolated. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-CALLS. Set completion only after a callback succeeded. Exercise failure, late completion and unrelated success with the same worker registry.

Use the predicate reader and matcher from mara-yfpyaf for the actual grammar queries. Check the profile, load budget and abandonment with real queries as well as modules. Keep all module checks and the existing contract assignment.

Reading an expression has no clock of its own. A class that repeats `\w` 500,000 times took 8.6 s in Blood against 0.6 s in Rust, and a 3 MiB class took 36 s. Show that the load limit of 10 seconds also covers the reading of the predicates, and that a query that passes it is abandoned as in Rust.

## Pins (from mara-4q8znw)

Check a cached language in the order of `load` in `crates/mara/src/grammar.rs`: the checksum of the grammar and its tags with `GrammarPin.check(wasm, tags)`, the UTF-8 of the tags, the checksum of the test query with `TestsPin.check(query)`, then the UTF-8 of that query. The first failure decides the message. A failed checksum gives the one found. All of `blood/engine/config.blood`.
