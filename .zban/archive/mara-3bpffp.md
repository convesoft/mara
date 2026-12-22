---
title: Report verification lost between two revisions of a lean project
status: done
type: feature
discovered_from: mara-2nm3z4
created_at: 2026-12-22T18:47:19Z
closed_at: 2026-12-22T20:07:21Z
---

In an Increment fixture, two tests verified `REQ-EDIT-REPLAY`. Removing the checkout writer test’s marker left one linked test. Project validation passed and `verification-gaps` returned no rows. A maintainer comparing that candidate with a reviewed baseline needs to see exactly which protection disappeared.

Extend the lean template alongside `REQ-LEAN-CHANGE-IMPACT`, `REQ-LEAN-VERIFICATION-GAPS` and `REQ-LEAN-ENFORCEMENT` in [the project guide](../docs/project.mara.md). Keep single-revision validation, `verification-gaps` and `tests-passed` usable independently.

## Export the reviewed baseline

- [x] Provide a reusable `verification-snapshot` query. Include stable item MIDs, readable IDs, revisions, status, required enforcement, individual `verifies`, `enforces` and `implements` links with declaration and location, requirement ancestry, governing decisions, and verification-gap risks with their targets and accepting decisions.
- [x] Define how the caller identifies each revision, checks format and scan compatibility, collects every page and establishes completeness even for an empty export. Document how to supply the exported rows through [request inputs](../docs/rules/index.mara.md#inputs-a-request-supplies). Only mark an input complete after checking the whole export.

## Compare protections with Soufflé

- [x] Expose a project-wide `verification-changes` view. Compare the entire baseline with the candidate, including deleted paths and items. A gate scoped to surviving IDs would miss deleted obligations. Preserve baseline identity in the result even when the candidate has no matching item.
- [x] Report lost or retargeted links, weaker enforcement, removed or retired obligations, newly accepted or expanded waivers, and changed, detached or retired governing decisions. Match individual declarations within a contract and relation. Another passing test or an unchanged link count cannot explain a loss.
- [x] Follow governing decisions and requirement ancestry in both revisions to identify affected dependents. Explain each finding with the originating change, affected MID and ID, relevant decision, dependency path and before/after evidence. Distinguish an edited decision that needs review from a proven loss of enforcement.
- [x] Ignore line shifts and moves when identity is clear. Report ambiguous matches explicitly. Return an explicit unavailable result for missing, incompatible, incomplete or truncated evidence, including scan failures on either side. Only a complete comparison can establish that there are no findings.

## Demonstrate the result

- [x] Through the real CLI on a fresh lean project, reproduce the two-test case. Assert a machine-readable finding naming `REQ-EDIT-REPLAY`, the lost `verifies` link and the original writer declaration, with no candidate match. Also replace one check with an unrelated one while keeping the count constant.
- [x] Cover deletion of a whole contract, a structural downgrade, a new waiver, a changed decision affecting a descendant, an ambiguous rename and an incomplete scan. Include unchanged, line-shift and identifiable move controls. Exercise pagination and a complete empty snapshot.
- [x] Document a reproducible export and comparison, including how a caller distinguishes reassessment from unavailable evidence. Keep Mara’s own rules aligned with the shipped template.

The caller selects and trusts the baseline, protects the comparison rules and scan scope, runs checks and authorizes exceptions. A retained marker cannot establish that an assertion still tests the same behavior. Generic non-test evidence remains deferred in `mara-n62j92`.

## Summary of Changes

- Lean and this repository register the query `verification-snapshot` and the view `verification-changes` over `.mara/rules/changes.dl`. docs/comparison.mara.md holds the contract, a script for export and comparison, the outcomes, the reasons for `unavailable` and the caller's duties.
- `mara.dl` version 2, which no release has yet, gains `content_revision` and `unread_document`.
- `crates/mara/tests/template/changes.rs` runs each case of this issue through the CLI on fresh lean projects: the two-test case, an unrelated replacement with the count unchanged, a deleted contract, a downgrade, new and wider waivers, a decision that reaches a descendant, an ambiguous rename, files that cannot be read on either side, paging, a complete empty export, and unchanged, shifted and moved controls.
- The script of the page ran as written on a fresh Git project with the pinned Rust grammar. It named `checkout_writer` while `project validate` was valid and `verification-gaps` empty.
- A project with 1,000 requirements exports 4,257 rows and compares in 0.2 s with a debug build. The time grew less than the size from 250 on.

## Decisions made

- ADR-BASELINE-EXPORT: a view over a supplied export, no gate and no Git access. One `complete` row says that the comparison was made, and an incomplete one shows no findings. The export states its number of records, so a lost page is found.
- ADR-LINK-BY-DECLARATION: file, suite and name identify a link. The export holds unlinked tests too, so that a marker on a test that was already there never passes for a move or rename.
- ADR-GOVERNING-BY-ANCESTRY: decisions reach requirements through parents and goals, not through mitigated or operational risks.
- `revision` changes when `item move` rewrites link paths. `content_revision` leaves these out, so a moved decision is not reported as edited.
- `unread_document` is a relation of its own. A new row in `source_complete` would change what existing programs read.
- A lost `implements`, and a test that now `enforces` what it verified, are `review`. Changed, retired, removed and detached decisions are `review` too, because none proves a lost check.
- An edited requirement alone gives no row, since the issue asks only for edited decisions. The page names this limit.
