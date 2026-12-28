---
title: Separate parsing from execution in the Blood port
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-3kesx7
created_at: 2026-12-28T19:17:38Z
closed_at: 2026-12-28T19:28:40Z
---

Keep two readers independent of host state and of the operations that use them. A grammar query has capture predicates that the tree-sitter C library leaves to the caller. A rule file needs a syntax tree before Mara can check the names and admit the program to Soufflé. Each reader can be checked in memory against the exact Rust inputs before either native runtime is linked.

Mara items: ADR-PORT-GRAMMARS, ADR-PROGRAM-PROFILE, ADR-PORT-ENGINE, ADR-PORT-TOOLS, REQ-PROGRAMS-ONLY-COMPUTE, REQ-PROGRAM-FAULTS-REPORTED, REQ-TEST-DECLARATIONS, REQ-CODE-MARKER-LINKS.

- [x] Select the representations and record the pinned acceptance, refusal, size and depth checks.
- [x] Split the two independent parsing outcomes from their consumers. Retain every existing contract under the issue that checks its whole effect.

**Proof** Compared the trial with the locked Rust binding using 10,794 query lines, 462 expressions, the 3,105 generated break expressions, 1,066 size cases and 1,439 other boundary cases. All matched. All 16 planted faults were detected. Rejected direct use of pkg/regex because of Unicode differences and smaller limits. Keep its useful tables, the exact Rust limits and the cost checks for long searches.

The rule parser produced the same tokens, tree fields, byte offsets and diagnostics in all 4,605 cases on both native and WebAssembly debug and release builds. The 1 MiB check and 11 controls passed. Separate experiments below the required stack caused crashes in trial processes. No change to a limit. The parser cannot admit or execute rules. mara-ztr2b2 retains every complete admission proof.

`dev checks` passed 1,110 nextest and 220 Vitest cases in a disposable copy. The project, schema and tracker passed. Both revision comparisons retained 1,282 tests. No missing checks among 208 enforcement rows. mara-yfpyaf and mara-d1mmj9 own production implementation. Real grammar and rule integration remain in mara-fqebca and mara-ztr2b2.
