---
title: Evaluate candidate-specific evidence from checks outside test runners
status: draft
type: feature
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-d3xr0p
created_at: 2026-12-22T18:47:32Z
---

Revisit when real projects can supply examples from at least two kinds of checks, such as a model checker and a differential comparison. A proof run, architectural check or benchmark can support a contract without being a test case. Investigate whether a shared lean input would improve on project-specific Soufflé relations.

Use [the results contract](../docs/results.mara.md) and [request inputs](../docs/rules/index.mara.md#inputs-a-request-supplies). Preserve REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE. This can proceed independently of detecting lost links between revisions.

- [ ] Collect real reports and identify which facts callers need across tools. Include bounds or assumptions that limit what a successful result establishes.
- [ ] Prototype with existing request inputs first. Record whether a reusable input is warranted and what remains specific to each project. Keep tool execution and collection with callers.
- [ ] If shared support is warranted, define how a result identifies the contract, check, exact candidate, relevant revisions and outcome. Specify how the consumer establishes freshness and completeness.
- [ ] Exercise current success, failure, missing or conflicting observations, an incomplete source, stale candidates and a changed check. Demonstrate that one successful result cannot mask an unmet obligation or be counted as a linked test.
- [ ] Document what the result establishes and how to explain a rejected or unavailable result.
