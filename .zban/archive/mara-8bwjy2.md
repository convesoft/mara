---
title: Diagnose Soufflé provenance failures on wide rule bodies
status: done
type: bug
discovered_from: mara-j4preg
created_at: 2026-12-14T12:01:14Z
closed_at: 2026-12-14T12:43:56Z
---

In gate_and_proof_growth_per_doubling, inline the 64 folded tag atoms into incoming, each with a wildcard second argument. Soufflé 2.5 aborts in provenance mode with “Requested arity not yet supported”. The gate passes on the sources but the report returns unavailable with a program fault.

- [x] Determine the supported width for provenance, reproduce at the boundary, and give the author an actionable diagnostic under REQ-PROGRAM-FAULTS-REPORTED and REQ-EXPLAIN-OUTCOMES.

## Summary of Changes

The CLI and browser now report the Soufflé 2.5 provenance limits and suggest helper relations in place of a C++ assertion with a build path.

## Proof

- Both pinned builds wrote rows at 19 literals. At 20 and 68 they aborted before writing output or replying. In Chromium and the CLI, the gate failed for the target and passed for the source. Reports explained the target at 19 and returned one program fault with no rows at 20 and 68.
- Compared 12 CLI requests against 4a0dcdf with 15, 16 and 64 inline folded tags. Only the four unavailable reports changed, each in its diagnostic alone. All counters matched. Eight helper rules restored the 64-tag proof in one run.
- The browser test checks one run on the arity fault and keeps the failed outcome when an aggregate prevents an explanation. Fast and full checks passed, including 33 release tests, both smoke runs, and the WebAssembly build and lint. Schema and project validation passed. The enforcement map showed no missing proof on accepted items.

## Decisions made

- Match the interpreter's arity abort in the report before its first reply. Counting source literals could reject rules that translation changes. Report both the 19-literal rule limit and the 20-column relation limit because the abort names neither the rule nor the relation.
- Leave a report without rows unavailable. Keep established rows, outcomes and completed proofs when only the explanation fails. A fallback evaluation would break the one-run contract. See ADR-SOUFFLE-AS-PROCESS.
