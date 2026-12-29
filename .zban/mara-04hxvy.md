---
title: Use Blood graph components for Mara's two cycle checks
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:33:02Z
---

Use pinned pkg/graph and dense checked indices. Group relation cycles by first original edge, produce ordered per-item locations and count original vertices and edges. Keep recursive program plan checks independent of component numbering.

Mara items: REQ-VALIDITY-COVERS-WHOLE-PROJECT, REQ-PROGRAMS-ONLY-COMPUTE, REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING, ADR-PROGRAM-PROFILE.

Check in disposable projects. Compare to Rust on reordered IDs, loops, parallel edges, disconnected components, chains and rings, and all plan counts. Exercise native and wasm, cacheable tests, exact check_steps and scaling. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-GRAPH. The original edge order, not component numbering, determines diagnostics. In the independent comparison, reversing IDs renumbered 2,830 of 3,010 graphs and changed no answer.
