---
title: Select checks, risks, gaps and related implementations for changed paths in lean
status: in-progress
type: feature
created_at: 2026-12-22T15:04:40Z
---

Given repo-relative paths, a lean project can find affected contracts and the code and risks linked to them. Keep joins in the shipped Soufflé program and preserve the existing views and validation rules. The engineering template and runtime evidence gates are out of scope.

- [ ] Specify REQ-LEAN-CHANGE-IMPACT and REQ-LEAN-VERIFICATION-GAPS alongside REQ-LEAN-GROUNDING and REQ-LEAN-ENFORCEMENT in docs/project.mara.md.
- [ ] Test affected-tests through project init, then ship all five views and synchronize Mara's configuration.
- [ ] Document a batch query and verify scope, waivers, incomplete scans and the project checks.
