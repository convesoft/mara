---
title: Keep local checks and review valid across clean updates from main
status: in-progress
type: task
created_at: 2026-12-23T12:56:59Z
---

Parallel pull requests repeatedly restart full local checks and independent review as other changes merge. Retain the required CI checks in ADR-CI-CHECKS and the existing branch updater.

- [ ] Tell issue owners when to rely on the updater and when to repeat local checks and review.
- [ ] Confirm the guidance covers clean updates, edits, conflict resolution and failing CI.
