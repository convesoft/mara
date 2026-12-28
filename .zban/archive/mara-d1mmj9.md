---
title: Parse a Mara rule file in memory in Blood
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-nwama4
  - mara-xxp8ea
discovered_from: mara-nwama4
created_at: 2026-12-28T19:17:38Z
closed_at: 2026-12-28T20:31:19Z
---

Read rule text, tokens, source locations and grammar into a pure syntax tree. Keep every accepted construct and each diagnostic's byte position, line, column and text. Preserve the depth limit of 100 at the same productions. Never run or admit an unchecked program. Include handling, resolution, admission and the complete 31 contract checks stay in mara-ztr2b2.

Mara items: ADR-PROGRAM-PROFILE, ADR-PORT-RULE-TREE, ADR-PORT-ENGINE, REQ-PROGRAMS-ONLY-COMPUTE, REQ-PROGRAM-FAULTS-REPORTED, REQ-PROJECT-AUTHORED-LOGIC.

- [x] Port tokens, syntax and places using flat lists for expressions and terms. Reuse Blood’s examples for the representation. Prove matching complete trees, tokens, locations and failures on the Rust inputs. Include shipped rules, malformed and deeply nested inputs, CRLF and non-ASCII text.
- [x] Confirm the original 1 MiB stack check on native and WebAssembly, all mutants detected, deterministic in-memory tests and work that scales with the source. Run dev checks and the Blood workspace checks in disposable copies.

**Proof** In disposable copies of 801e5a64, on 0f90c49c. Tokens, trees, places and failures matched the Rust parser with no difference on the 4,605 trial inputs, on a newer set of 5,675 that overlaps it, and on 12,000 random token edits with a new seed. Each set ran native and as WebAssembly, in debug and release, and gave the same answers on a 1 MiB stack. All 14 planted faults failed the workspace's own tests, and a copy with only a comment added passed them. All 51 Blood tests passed cold. Warm, 49 were cached and the two doubling tests ran again, because Blood caches no test that reads the step count. The 44 lexer, parser and place tests also passed in release. `dev blood check` passed with one lint advice in `mara/program.blood`, which this change does not touch. `dev verify blood` passed 55 of 55. `dev checks` passed 1,110 nextest and 220 Vitest cases.

**Limits** The comparison with Rust lives only in scratch scripts. The tests here hold answers recorded from Rust, so they do not notice a later change to the Rust grammar. Offsets are 32-bit: a text of 4 GiB or more traps, where Rust wraps. No admission code exists yet in Blood, so the check of both together is a task of mara-ztr2b2. A shared set of answers for both parsers is a follow-up issue discovered from this one.
