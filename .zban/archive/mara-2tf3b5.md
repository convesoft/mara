---
title: Keep local checks and review valid across clean updates from main
status: done
type: task
created_at: 2026-12-23T12:56:59Z
closed_at: 2026-12-23T12:58:41Z
---

Parallel pull requests repeatedly restart full local checks and independent review as other changes merge. Retain the required CI checks in ADR-CI-CHECKS and the existing branch updater.

- [x] Tell issue owners when to rely on the updater and when to repeat local checks and review.
- [x] Confirm the guidance covers clean updates, edits, conflict resolution and failing CI.

## Summary of Changes

AGENTS.md and the branch updater guide now distinguish a clean update from a change that needs fresh checks and independent review. The seven active language threads received the policy. The updater, required CI and ADR-CI-CHECKS are unchanged.

Compared the instructions with the updater's selection and conflict handling. Schema and project validation passed, and the enforcement map showed no missing checks.

## Decisions made

The maintainer chose to let the updater and CI handle clean merges from main. An edit or conflict resolution still requires full local checks and a fresh review.
