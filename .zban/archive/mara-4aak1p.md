---
title: Publish a tags query for Apex with its triggers
status: done
type: feature
priority: high
tags:
  - p1
  - apex
  - indexing
parent: mara-yp4pek
discovered_from: mara-6ffhsm
created_at: 2026-12-23T11:21:09Z
closed_at: 2026-12-23T11:29:01Z
---

The `tags.scm` of tree-sitter-sfapex 3.0.2 leaves out triggers and constructors, so a marker above a trigger belongs to the file. An Apex declaration also starts with its annotations, so a marker above `@IsTest` belongs to the class around the method. The catalog entry of mara-6ffhsm needs a query at a merged commit of `main` (ADR-OWN-TAGS-QUERIES).

- [x] Add `queries/apex/tags.scm` for classes, interfaces, enums, methods, constructors and triggers, and the published grammar as a fixture.
- [x] Give a marker above annotations to the declaration that starts with them.
- [x] Show marker owners, overloads, lookalikes in strings and the fallback through the CLI with the grammar in the cache.

Implements REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `queries/apex/tags.scm` finds classes, interfaces, enums, methods, constructors and triggers. The fixture is the WebAssembly file of tree-sitter-sfapex 3.0.2, equal in its repository and its npm package.
- `Outline::new` stops at an attribute where a declaration starts. Before, a marker above `@IsTest` belonged to the class around the method, and one above an annotated class to the file. A decorated TypeScript class follows the same rule.
- `crates/mara/tests/code/apex.rs` drives the CLI over a class, a trigger and an anonymous script. It covers annotations, overloads, `//` in strings, a marker above a trigger and the fallback without the grammar. A unit test in `crates/mara-engine/src/code/tests.rs` covers the owner rule.
- The tests give a debug build 60 s to load a grammar. It takes about 3.4 s of CPU time for Apex, against 0.25 s in a release build, and passed the shipped limit of 10 s on a busy machine.
- Mara items: REQ-CODE-MARKER-LINKS, ADR-OWN-TAGS-QUERIES.

## Decisions made

- Mara keeps the whole Apex tags query (ADR-OWN-TAGS-QUERIES, now also for a release whose query leaves out declarations). Joining a supplement to the upstream file would need two URLs for six patterns.
- Properties, fields, static blocks and enum constants are no declarations. A marker above one belongs to the class or enum around it.
