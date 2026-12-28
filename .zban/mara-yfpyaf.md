---
title: Evaluate text predicates of grammar queries in Blood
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

Parse the raw predicate steps and captures that tree-sitter supplies and implement the same query decisions as its pinned Rust binding. This is the pure part of mara-fqebca. The C library does not evaluate these predicates. Use Blood 0.0.25, including compatible tables from pkg/regex. Preserve supported Unicode properties, byte semantics, grouping, capture quantifiers, literal comparisons and refusal reasons. Keep the 250 nesting limit and the 10 MiB size check for each compiled direction. Do not inherit smaller limits from the package or bypass the original limits.

Mara items: ADR-PORT-GRAMMARS, ADR-PORT-PREDICATES, ADR-PORT-ENGINE, ADR-LIMIT-STOPS-NOT-CRASHES, REQ-TEST-DECLARATIONS, REQ-CODE-MARKER-LINKS.

- [ ] Compile and search in memory. Compare predicate decisions, settings, quantifiers and failures against the locked Rust binding and the queries of all 13 languages. Test the size and depth boundaries, malformed sequences, Unicode breaks, byte offsets and expressions beyond the package limits.
- [ ] Include the previous differences and negative controls. Check the actual cache and work growth. Keep license notices and reproducible table sources. Run dev checks and the Blood workspace checks in disposable copies. Verify the public interface used for evaluating actual captures in mara-fqebca.
