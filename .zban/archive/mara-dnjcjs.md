---
title: Read project and schema TOML with source positions
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:33:02Z
closed_at: 2026-12-28T21:22:58Z
---

Port the configuration and schema readers and inspections. Reuse pinned pkg/toml for proven spans. Preserve table forms, ordered diagnostics, explicit defaults and source ranges. Surface spans used by edits without reformatting.

Mara items: ADR-TOML-PROJECT-FILES, REQ-SCHEMA-DEFINES-VOCABULARY, REQ-SCHEMA-INSPECTION, REQ-INVALID-ROWS-REPORTED, ADR-CONSUMERS-IN-CONFIGURATION.

Check in disposable projects. Port all config and schema assertions. Compare valid and invalid TOML in both line endings, Unicode offsets, repeated keys, program consumers and schema get/list. Classify any library wording case separately. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Proof

The configuration, the schema, include patterns and repository URLs are read in Blood: `blood/tomlread` gives values with their spans, and `config.blood`, `rules.blood`, `repository.blood`, `schema.blood`, `pattern.blood` and `toml_file.blood` in `blood/engine` give what Mara reads of them.

- `dev verify toml`: 52 of 52 checks pass. Rust and Blood, native and as WebAssembly without imports, give the same bytes for 70,396 records: values with spans, defaults, diagnostics with their order, lines and words. Seeds 2, 3 and 4 with 80,000 random records each also pass.
- The comparison finds each of its 16 planted faults, and nothing in three unchanged copies. The first generator missed two: a table that a dotted key marks after a longer header implied it, and two runs of zeros of equal length in an IPv6 address. Both states are generated now.
- The 49,287 files of the earlier trial give the same answers in both.
- `dev blood test`: 137 of 137 pass. They hold the 25 Rust tests of the configuration, the rules and the schema and the 5 of patterns, assertion by assertion.
- Work grows at most 2.3 times per doubling for 48 forms of growing files and 3 of patterns. A linear key lookup and a linear line lookup each fail those tests.
- `dev verify engine`: 64 of 64 checks pass. `dev verify blood`: 99 of 99 pass, with the new pure tests cached on a second run.

No message differs from Rust, so the approval for other library wording is not used here.

Rejected:

- Blood's `pkg/toml` alone. It differed on 16,851 of 49,287 files: it refuses a byte order mark, large integers and more than 64 levels, and places errors elsewhere.
- A `Map` for the keys of a table. It has no seed, so chosen keys can make each lookup slow. A `BTreeMap` cannot be slowed that way.

Not here: patterns of ignore files (ADR-PORT-IGNORE), and the output of `schema list` and `schema get`, which needs the JSON writer and paging of other issues. This issue gives them the declarations and their lookups.

The output of `schema list` and `schema get` moved to mara-p0w5qd.
