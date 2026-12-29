---
title: Use Blood graph components for Mara's two cycle checks
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:33:02Z
closed_at: 2026-12-29T11:08:42Z
---

Use pinned pkg/graph and dense checked indices. Group relation cycles by first original edge, produce ordered per-item locations and count original vertices and edges. Keep recursive program plan checks independent of component numbering.

Mara items: REQ-VALIDITY-COVERS-WHOLE-PROJECT, REQ-PROGRAMS-ONLY-COMPUTE, REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING, ADR-PROGRAM-PROFILE.

Check in disposable projects. Compare to Rust on reordered IDs, loops, parallel edges, disconnected components, chains and rings, and all plan counts. Exercise native and wasm, cacheable tests, exact check_steps and scaling. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-GRAPH. The original edge order, not component numbering, determines diagnostics. In the independent comparison, reversing IDs renumbered 2,830 of 3,010 graphs and changed no answer.

## Summary of Changes

`blood/engine/cycles.blood` finds the cycles of an acyclic relation and counts the plan versions of a recursive rule, both on the strongly connected components of Blood's `pkg/graph`, locked at v0.0.25. `blood/engine/names.blood` holds the list of names and the label that messages use. The snapshot, the other parts of the messages and the other rules of a plan stay with their issues.

Proof: `dev verify cycles` passes 52 of 52.

- 8,569 records agree with Rust's validation and admission, natively and as WebAssembly without imports: findings, items, lines, messages, order, check steps and plan versions. They hold every graph of up to three items, loops, parallel edges, alternating and separate rings, chains of 6,000 items, rings of 20,000 rules, IDs in the opposite order, and rules in three orders.
- Reversing the numbers of the nodes renumbers components and changes no answer.
- Each of 13 planted faults changes an answer. A scan for each item and an edge for each pair of head and atom each fail their scaling test.
- A reply that is cut, lacks an answer or has one more is refused, from Rust, native code and WebAssembly.
- `dev blood test` passes 373 tests, with both Rust tests of this part assertion by assertion. The two scaling tests stay within 2.3 for each doubling on eight shapes each.

Difference from Rust: Rust makes an edge for each pair of head and atom of a rule, so `a1(x), ..., an(x) :- b1(x), ..., bn(x).` beside any plan costs n² edges. Blood gives the rule a node of its own. The answers are the same.

Not proved: a graph of 4,294,967,295 nodes or edges, whose refusal is tested only at the check of the width, and the use by validation and admission, which do not exist yet.

Rejected:

- The order of the component numbers. It changes 331 answers.
- Code for the whole refusal of a plan. It needs the resolved rules of mara-ztr2b2.
- A failure of the package for a node outside the graph. The numbers come from the graph itself, so the engine reads the members of each component instead.
