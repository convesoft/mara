---
title: Separate parsing from execution in the Blood port
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-3kesx7
created_at: 2026-12-28T19:17:38Z
---

Keep two readers independent of host state and of the operations that use them. A grammar query has capture predicates that the tree-sitter C library leaves to the caller. A rule file needs a syntax tree before Mara can check the names and admit the program to Soufflé. Each reader can be checked in memory against the exact Rust inputs before either native runtime is linked.

Mara items: ADR-PORT-GRAMMARS, ADR-PROGRAM-PROFILE, ADR-PORT-ENGINE, ADR-PORT-TOOLS, REQ-PROGRAMS-ONLY-COMPUTE, REQ-PROGRAM-FAULTS-REPORTED, REQ-TEST-DECLARATIONS, REQ-CODE-MARKER-LINKS.

- [ ] Select the representations and record the pinned acceptance, refusal, size and depth checks.
- [ ] Split the two independent parsing outcomes from their consumers. Retain every existing contract under the issue that checks its whole effect.
