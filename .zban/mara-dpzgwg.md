---
title: Document the GitHub Actions policy for the branch updater
status: in-progress
type: task
discovered_from: mara-tkfj9s
created_at: 2026-12-22T20:38:58Z
---

The first auto-merge event for #202 failed at startup. GitHub blocks pull_request_target in public repositories unless an Actions policy allows the event. The manual dispatch succeeded because it uses a different event. Make the setup for ADR-CI-CHECKS reproducible.

- [ ] Document the repository policy and the exact workflow path in the existing operator guide.
- [ ] Compare the instructions with the active GitHub policy and validate the documentation.
