---
title: Evaluate text predicates of grammar queries in Blood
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
closed_at: 2026-12-28T20:34:14Z
---

Parse the raw predicate steps and captures that tree-sitter supplies and implement the same query decisions as its pinned Rust binding. This is the pure part of mara-fqebca. The C library does not evaluate these predicates. Use Blood 0.0.25, including compatible tables from pkg/regex. Preserve supported Unicode properties, byte semantics, grouping, capture quantifiers, literal comparisons and refusal reasons. Keep the 250 nesting limit and the 10 MiB size check for each compiled direction. Do not inherit smaller limits from the package or bypass the original limits.

Mara items: ADR-PORT-GRAMMARS, ADR-PORT-PREDICATES, ADR-PORT-ENGINE, ADR-LIMIT-STOPS-NOT-CRASHES, REQ-TEST-DECLARATIONS, REQ-CODE-MARKER-LINKS.

- [x] Compile and search in memory. Compare predicate decisions, settings, quantifiers and failures against the locked Rust binding and the queries of all 13 languages. Test the size and depth boundaries, malformed sequences, Unicode breaks, byte offsets and expressions beyond the package limits.
- [x] Include the previous differences and negative controls. Check the actual cache and work growth. Keep license notices and reproducible table sources. Run dev checks and the Blood workspace checks in disposable copies. Verify the public interface used for evaluating actual captures in mara-fqebca.

## Proof

`dev verify predicates` passes 28 of 28 checks with the seeds 1 and 20261228. Each run compares 27,404 or 27,399 answers with the locked crates, among them 11,081 lines for the queries of all 13 languages with real captures, and finds all 18 planted faults. The original inputs of the trial also agree: 1,439 expressions at limits, 3,105 with break properties, 462 others, 344 on every scalar value and 1,066 sizes. `dev blood test` passes 56 tests, cold and warm. The two that count work run each time. `dev blood check`, `dev verify blood` (99 of 99) and `dev checks` pass.

A search follows all ways through the expression at each byte, so it takes at most the steps of the program times the bytes. The crate caches sets of steps instead. It is up to about 180 times faster where a few sets repeat (250 nested stars on 256 KiB: 55 ms against 0.3 ms), and slower than Blood on the expressions with the most steps (`[ab]{0,20000}c` on 20,000 bytes: 0.9 s against 1.5 s). The slowest expression to read is a class that repeats `\w`: 17 µs for each against 1.1 µs, in step with its length.

Ruled out: giving the expression to `pkg/regex`, which has smaller limits and lacks the break properties, and raising a limit after a refusal.

## Review of 2111d9aa

An independent review found three defects, and the comparison had missed the first two, because no input repeated a class under another flag or put a character and stray bytes before a boundary.

- The nodes of classes were shared without regard to `x`, so `^[a ](?x:[a ])$` and the size of `(?:[a ](?x:[a ])){93621}` were wrong. The key now holds every flag that changes a class: `i`, `s`, `R`, `x` and, as the kind, `u`. Leaving out any one of the five changes answers of the new inputs.
- The character before a boundary had to end at the boundary. `decode_last` of regex-automata also takes one that is followed by bytes that continue nothing. This decides `\b`, `\B`, `\>`, `\<` and all four `\b{...}` with Unicode. The character after a boundary was right.
- With an empty package cache every Blood command but `pkg` failed. `scripts/blood` now fetches the locked packages when `blood --frozen pkg fetch` finds one missing. The lock file stays as it is, a wrong hash stops the run, and a full cache needs no network and 4 ms.

`dev verify predicates` passes 33 of 33 checks with the seeds 1, 2 and 3, comparing 41,121, 41,104 and 41,112 answers, and finds all 21 planted faults, among them both defects. The new inputs find 128 and 771 differing expressions on 2111d9aa and none now, also not with 40 more seeds. `dev verify blood` passes 103 of 103, `dev blood test` 59 tests cold and warm. `dev blood check` and `dev checks` pass.

Ruled out: no longer sharing the nodes of classes, which would give up the bound on repeated classes, and fetching packages in `dev setup`, which would leave direct runs of `scripts/blood` broken.
