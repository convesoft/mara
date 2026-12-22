---
title: Report verification lost between two revisions of a lean project
status: todo
type: feature
discovered_from: mara-2nm3z4
created_at: 2026-12-22T18:47:19Z
---

A maintainer comparing a candidate with a trusted baseline needs to see which protections changed, even when every contract still has a check. In an Increment fixture, two tests verified REQ-EDIT-REPLAY. Removing only the checkout writer test's marker left one linked test, an empty verification-gaps view and a successful project validation. Removing the last marker correctly exposed a gap.

Extend the lean template alongside REQ-LEAN-CHANGE-IMPACT, REQ-LEAN-VERIFICATION-GAPS and REQ-LEAN-ENFORCEMENT in [the project guide](../docs/project.mara.md). Keep the existing single-revision checks useful on their own.

- [ ] Specify the baseline facts a caller supplies and how to identify contracts and declarations across revisions. Keep Git and the decision to accept a change with the caller.
- [ ] Expose a Soufflé view such as `verification-changes` with the affected contract and before/after evidence for lost `verifies`, `enforces` or `implements` links, weaker enforcement, newly accepted waivers and changed or retired governing decisions.
- [ ] Surface missing or incomplete snapshots as unavailable. Include removed paths and distinguish moves and line shifts from lost protection wherever identity permits. Report uncertainty when it does not.
- [ ] Exercise the two-check example through the real CLI on a fresh lean project. Detect removal of just one link even when another check remains. Include an unchanged control, a line shift, a weakened structural check, a new waiver and an incomplete scan.
- [ ] Document a reproducible comparison and keep Mara's own rules aligned with the shipped template.
