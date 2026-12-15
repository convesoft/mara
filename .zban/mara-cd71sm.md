---
title: Make proof record labels deterministic across native and browser hosts
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-ecnpg6
created_at: 2026-12-15T15:48:22Z
---

The full engineering fixture in mara-ecnpg6 explains `placed` for NEED-ONE with `at(record #3)` on the CLI and `at(record #2)` in WebAssembly. Neon reproduced the difference. The reduced program hides it.

- [ ] Start numbering afresh for each root proof. Reserve `record #0` for nil. Assign consecutive positive labels from 1 on first encounter of each (canonical record type, record handle) across the root, expanded subproofs and non-wildcard negations. Reuse labels through aliases. Distinguish unrelated types even when handles coincide.
- [ ] Preserve explanations, output order, wildcard negations and literal symbol text. Never drop a record or refuse a proof just because it contains one. Keep one root command per selected row, with no extra evaluations. Apply the 1,000-step and 32 KiB proof limits to the labelled result and preserve timeout behavior.
- [ ] Remove the mask and compare CLI and Chromium results exactly. Cover the full `placed` case, numbering reset between roots, repeated and distinct records, aliases, unrelated types of equal and different arities sharing a handle, nil, negations, expanded subproofs and mixed record/symbol atoms with literal lookalikes. Check human and JSON output.
- [ ] If build scripts or patches change, rebuild both pinned Soufflé hosts and invalidate stale local, Nx and CI caches for both. Verify that changing the shared input rebuilds both artifacts.
- [ ] Document the rule with the implementation under REQ-SAME-RESULT-ON-EVERY-HOST, REQ-EXPLAIN-OUTCOMES and ADR-SOUFFLE-ROOT-PROOFS. Check work counters and proof scaling under REQ-NEAR-LINEAR-SCALING.

## Implementation guidance

The orchestrator found that `query report` prints the literal sequence `", record #99, "` unescaped inside a symbol in a mixed atom. Two different record arities also both printed `#1`. Rewriting flattened text can corrupt user data or merge distinct records.

Prefer a small shared patch to the typed provenance formatter in pinned Soufflé 2.5 before flattening and byte accounting. Inspect `ExplainProvenance.h::decodeArguments` and the top-level `explain` in `ExplainProvenanceImpl.h`. Resolve type qualifiers through aliases (see `skipAliasesType`).
