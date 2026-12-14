---
title: Investigate the cost of explaining many rows of one relation
status: in-progress
type: task
discovered_from: mara-j4preg
created_at: 2026-12-14T12:01:14Z
---

On the hub project in gate_and_proof_growth_per_doubling, use incoming(m,s) :- edge(_,s,m,_,_), item(s,_,_,_,_,_), title(s,t), folded(t,_). At 16,000 incoming rows query report exceeded the default 10 s even with indexed leaves. Soufflé 2.5 used about a core. ExplainProvenanceImpl.h calls findTuple for each command and iterates the output relation from the beginning.

- [ ] Determine whether the pinned interpreter can avoid the scan without changing proof selection, diagnostics or evaluation limits. Record the result against REQ-EXPLAIN-OUTCOMES and REQ-NEAR-LINEAR-SCALING.
