---
title: Diagnose Soufflé provenance failures on wide rule bodies
status: in-progress
type: bug
discovered_from: mara-j4preg
created_at: 2026-12-14T12:01:14Z
---

In gate_and_proof_growth_per_doubling, inline the 64 folded tag atoms into incoming, each with a wildcard second argument. Soufflé 2.5 aborts in provenance mode with “Requested arity not yet supported”. The gate passes on the sources but the report returns unavailable with a program fault.

- [ ] Determine the supported width for provenance, reproduce at the boundary, and give the author an actionable diagnostic under REQ-PROGRAM-FAULTS-REPORTED and REQ-EXPLAIN-OUTCOMES.
