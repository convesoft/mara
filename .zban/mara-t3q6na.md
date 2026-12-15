---
title: Require complete results before the engineering gates report a pass
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-46j65e
created_at: 2026-12-15T14:24:29Z
---

A caller can supply a passing CI shard and omit the failing shard for the same candidate and revisions. At 1326cb1 the engineering template passed a Validation in `release-ready` with that partial input, but failed when given both results. A supplied failure settles the gate. A pass cannot settle it until all results are in because the worst matching result wins. The same rule applies to Verifications. This overturns the 2026-11-16 decision in mara-46j65e.

- [ ] In the shipped engineering template, require completeness of the relevant result source for a passing aggregate. A matching pass with incomplete input is unavailable. A matching fail, error or inconclusive still fails immediately. Absent or stale results stay unavailable for incomplete input and pending for complete input.
- [ ] Cover both verification_result and validation_result, current revisions and candidate or context, mixed evidence, verified and release-ready, status queries, views and explanations. Test real requests with and without --complete. Keep code evidence independent of result-source flags.
- [ ] Update docs/template/readiness.mara.md and upgrade guidance. Explain the effect on RC users, how to mark a complete source, and how to review changes to project-owned rules. Do not overwrite or silently migrate user rules.
- [ ] Keep CLI and host parity, performance fixtures, work counters and scaling checks current. Do not change generic input handling or project validity.

See REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-TEMPLATE-GATES-PROVE-READINESS, REQ-UNAVAILABLE-NOT-PARTIAL and ADR-RESULTS-BOUND-TO-BOTH-REVISIONS.
