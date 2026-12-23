---
title: Let each increment thread take its reviewed pull request through squash auto-merge
status: in-progress
type: task
created_at: 2026-12-23T10:19:17Z
---

The maintainer now assigns issues to independent `$increment` threads. Replace the rewrite-era handoff with one owner for each issue and its pull request. Preserve ADR-CI-CHECKS and the configured GitHub account restriction in [Update reviewed branches](../docs/distribution.mara.md#update-reviewed-branches).

- [ ] Give the issue owner responsibility for escalation, evidence and independent review.
- [ ] Document when to enable or disable squash auto-merge and what to do when a branch conflicts or checks fail.
- [ ] Check the branch updater still selects only the configured account and validate the contributor instructions and Mara project.
