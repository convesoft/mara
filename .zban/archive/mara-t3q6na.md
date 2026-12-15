---
title: Require complete results before the engineering gates report a pass
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-46j65e
created_at: 2026-12-15T14:24:29Z
closed_at: 2026-12-15T15:11:06Z
---

A caller can supply a passing CI shard and omit the failing shard for the same candidate and revisions. At 1326cb1 the engineering template passed a Validation in `release-ready` with that partial input, but failed when given both results. A supplied failure settles the gate. A pass cannot settle it until all results are in because the worst matching result wins. The same rule applies to Verifications. This overturns the 2026-11-16 decision in mara-46j65e.

- [x] In the shipped engineering template, require completeness of the relevant result source for a passing aggregate. A matching pass with incomplete input is unavailable. A matching fail, error or inconclusive still fails immediately. Absent or stale results stay unavailable for incomplete input and pending for complete input.
- [x] Cover both verification_result and validation_result, current revisions and candidate or context, mixed evidence, verified and release-ready, status queries, views and explanations. Test real requests with and without --complete. Keep code evidence independent of result-source flags.
- [x] Update docs/template/readiness.mara.md and upgrade guidance. Explain the effect on RC users, how to mark a complete source, and how to review changes to project-owned rules. Do not overwrite or silently migrate user rules.
- [x] Keep CLI and host parity, performance fixtures, work counters and scaling checks current. Do not change generic input handling or project validity.

See REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-TEMPLATE-GATES-PROVE-READINESS, REQ-UNAVAILABLE-NOT-PARTIAL and ADR-RESULTS-BOUND-TO-BOTH-REVISIONS.

## Decisions made

- Applied the decision in mara-46j65e after selecting the worst matching result for each check and target. An incomplete source can establish failure, but a missing CI shard can overturn a pass. Each result source has its own completeness flag.
- Existing projects opt in by comparing and merging the stable template's outcome rules and helper relations. Installation leaves their rules intact.

## Summary of Changes

Updated the engineering template, its readiness guide, and the RC upgrade instructions. Five tests failed on the old rules, including a release gate that passed both items on partial input. All 25 focused readiness and code tests passed with the fix. A disposable project reported the supplied pass and absent completeness fact, passed with the flag, and failed on mixed input without it.

The warm daemon test checks the outcome, proof, and program run count. Browser tests compare the real corpus with CLI direct mode. Project fix made no changes. Schema and project validation, both enforcement-map pages, the five relevant enforcement-link queries, zban check, checks:fast, and the full exclusive checks passed, including all 34 selected optimized tests.
