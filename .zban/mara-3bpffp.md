---
title: Report verification lost between two revisions of a lean project
status: in-progress
type: feature
discovered_from: mara-2nm3z4
created_at: 2026-12-22T18:47:19Z
---

In an Increment fixture, two tests verified `REQ-EDIT-REPLAY`. Removing the checkout writer test’s marker left one linked test. Project validation passed and `verification-gaps` returned no rows. A maintainer comparing that candidate with a reviewed baseline needs to see exactly which protection disappeared.

Extend the lean template alongside `REQ-LEAN-CHANGE-IMPACT`, `REQ-LEAN-VERIFICATION-GAPS` and `REQ-LEAN-ENFORCEMENT` in [the project guide](../docs/project.mara.md). Keep single-revision validation, `verification-gaps` and `tests-passed` usable independently.

## Export the reviewed baseline

- [ ] Provide a reusable `verification-snapshot` query. Include stable item MIDs, readable IDs, revisions, status, required enforcement, individual `verifies`, `enforces` and `implements` links with declaration and location, requirement ancestry, governing decisions, and verification-gap risks with their targets and accepting decisions.
- [ ] Define how the caller identifies each revision, checks format and scan compatibility, collects every page and establishes completeness even for an empty export. Document how to supply the exported rows through [request inputs](../docs/rules/index.mara.md#inputs-a-request-supplies). Only mark an input complete after checking the whole export.

## Compare protections with Soufflé

- [ ] Expose a project-wide `verification-changes` view. Compare the entire baseline with the candidate, including deleted paths and items. A gate scoped to surviving IDs would miss deleted obligations. Preserve baseline identity in the result even when the candidate has no matching item.
- [ ] Report lost or retargeted links, weaker enforcement, removed or retired obligations, newly accepted or expanded waivers, and changed, detached or retired governing decisions. Match individual declarations within a contract and relation. Another passing test or an unchanged link count cannot explain a loss.
- [ ] Follow governing decisions and requirement ancestry in both revisions to identify affected dependents. Explain each finding with the originating change, affected MID and ID, relevant decision, dependency path and before/after evidence. Distinguish an edited decision that needs review from a proven loss of enforcement.
- [ ] Ignore line shifts and moves when identity is clear. Report ambiguous matches explicitly. Return an explicit unavailable result for missing, incompatible, incomplete or truncated evidence, including scan failures on either side. Only a complete comparison can establish that there are no findings.

## Demonstrate the result

- [ ] Through the real CLI on a fresh lean project, reproduce the two-test case. Assert a machine-readable finding naming `REQ-EDIT-REPLAY`, the lost `verifies` link and the original writer declaration, with no candidate match. Also replace one check with an unrelated one while keeping the count constant.
- [ ] Cover deletion of a whole contract, a structural downgrade, a new waiver, a changed decision affecting a descendant, an ambiguous rename and an incomplete scan. Include unchanged, line-shift and identifiable move controls. Exercise pagination and a complete empty snapshot.
- [ ] Document a reproducible export and comparison, including how a caller distinguishes reassessment from unavailable evidence. Keep Mara’s own rules aligned with the shipped template.

The caller selects and trusts the baseline, protects the comparison rules and scan scope, runs checks and authorizes exceptions. A retained marker cannot establish that an assertion still tests the same behavior. Generic non-test evidence remains deferred in `mara-n62j92`.
