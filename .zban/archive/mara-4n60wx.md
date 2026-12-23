---
title: Let each increment thread take its reviewed pull request through squash auto-merge
status: done
type: task
created_at: 2026-12-23T10:19:17Z
closed_at: 2026-12-23T10:26:05Z
---

The maintainer now assigns issues to independent `$increment` threads. Replace the rewrite-era handoff with one owner for each issue and its pull request. Preserve ADR-CI-CHECKS and the configured GitHub account restriction.

- [x] Give the issue owner responsibility for escalation, evidence and independent review.
- [x] Document when to enable or disable squash auto-merge and what to do when a branch conflicts or checks fail.
- [x] Check the branch updater still selects only the configured account and validate the contributor instructions and Mara project.

## Summary of Changes

The issue owner now obtains independent review of the current head and follows the pull request through merge. The updater still selects the configured account and reports an invalid MARA_UPDATER_ACTOR_ID by name. ADR-CI-CHECKS and branch protection are unchanged.

The full local checks passed. After clarifying review of fixes, the worktree CLI reported no schema or project errors. The updater tests cover unauthorized accounts, conflicting heads and oldest-first selection.

## Decisions made

The maintainer chose independent `$increment` threads. A separate integration handoff is no longer required. [Update reviewed branches](../../docs/distribution.mara.md#update-reviewed-branches) describes the account restriction and review boundary.
