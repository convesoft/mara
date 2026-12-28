---
title: Parse a Mara rule file in memory in Blood
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-nwama4
  - mara-xxp8ea
discovered_from: mara-nwama4
created_at: 2026-12-28T19:17:38Z
---

Read rule text, tokens, source locations and grammar into a pure syntax tree. Keep every accepted construct and each diagnostic's byte position, line, column and text. Preserve the depth limit of 100 at the same productions. Never run or admit an unchecked program. Include handling, resolution, admission and the complete 31 contract checks stay in mara-ztr2b2.

Mara items: ADR-PROGRAM-PROFILE, ADR-PORT-RULE-TREE, ADR-PORT-ENGINE, REQ-PROGRAMS-ONLY-COMPUTE, REQ-PROGRAM-FAULTS-REPORTED, REQ-PROJECT-AUTHORED-LOGIC.

- [ ] Port tokens, syntax and places using flat lists for expressions and terms. Reuse Blood’s examples for the representation. Prove matching complete trees, tokens, locations and failures on the Rust inputs. Include shipped rules, malformed and deeply nested inputs, CRLF and non-ASCII text.
- [ ] Confirm the original 1 MiB stack check on native and WebAssembly, all mutants detected, deterministic in-memory tests and work that scales with the source. Run dev checks and the Blood workspace checks in disposable copies. Verify integration with the admission pass in mara-ztr2b2.
