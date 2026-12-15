---
title: Make proof record labels deterministic across native and browser hosts
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-ecnpg6
created_at: 2026-12-15T15:48:22Z
closed_at: 2026-12-15T16:50:19Z
---

The full engineering fixture in mara-ecnpg6 explains `placed` for NEED-ONE with `at(record #3)` on the CLI and `at(record #2)` in WebAssembly. Neon reproduced the difference. The reduced program hides it.

- [x] Start numbering afresh for each root proof. Reserve `record #0` for nil. Assign consecutive positive labels from 1 on first encounter of each (canonical record type, record handle) across the root, expanded subproofs and non-wildcard negations. Reuse labels through aliases. Distinguish unrelated types even when handles coincide.
- [x] Preserve explanations, output order, wildcard negations and literal symbol text. Never drop a record or refuse a proof just because it contains one. Keep one root command per selected row, with no extra evaluations. Apply the 1,000-step and 32 KiB proof limits to the labelled result and preserve timeout behavior.
- [x] Remove the mask and compare CLI and Chromium results exactly. Cover the full `placed` case, numbering reset between roots, repeated and distinct records, aliases, unrelated types of equal and different arities sharing a handle, nil, negations, expanded subproofs and mixed record/symbol atoms with literal lookalikes. Check human and JSON output.
- [x] If build scripts or patches change, rebuild both pinned Soufflé hosts and invalidate stale local, Nx and CI caches for both. Verify that changing the shared input rebuilds both artifacts.
- [x] Document the rule with the implementation under REQ-SAME-RESULT-ON-EVERY-HOST, REQ-EXPLAIN-OUTCOMES and ADR-SOUFFLE-ROOT-PROOFS. Check work counters and proof scaling under REQ-NEAR-LINEAR-SCALING.

## Implementation guidance

The orchestrator found that `query report` prints the literal sequence `", record #99, "` unescaped inside a symbol in a mixed atom. Two different record arities also both printed `#1`. Rewriting flattened text can corrupt user data or merge distinct records.

Prefer a small shared patch to the typed provenance formatter in pinned Soufflé 2.5 before flattening and byte accounting. Inspect `ExplainProvenance.h::decodeArguments` and the top-level `explain` in `ExplainProvenanceImpl.h`. Resolve type qualifiers through aliases (see `skipAliasesType`).

## Summary of Changes

- The full `placed` report now shows `at(record #1)` on the CLI and in Chromium. The host suite compares the entire report without masking text.
- Verified nil, record identity, aliases, hostile symbol text, root resets, negations, expansion, byte and step limits, and work counters. In a one-second run all 60 rows stayed in order and the completed proof survived the timeout.
- Rebuilt both pinned hosts after a shared patch change. Checked stale cache rejection and upstream licenses. Fast and full checks passed on omair, including `gate_and_proof_growth_per_doubling`.

## Decisions made

- Number visible records in Soufflé's typed formatter, keyed by canonical record type and handle for one root and its expansions. Skip wildcard negations and truncated references because the report hides their values (REQ-EXPLAIN-OUTCOMES, ADR-SOUFFLE-AS-PROCESS, ADR-SOUFFLE-ROOT-PROOFS).
- Apply one patch on both hosts and check its checksum with each build script before reuse. Keep the WebAssembly-specific patch check (ADR-SHARED-SOUFFLE-PATCH, REQ-SAME-RESULT-ON-EVERY-HOST).
