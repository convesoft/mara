---
title: Check which tests run when coverage cannot see the code
status: in-progress
type: task
priority: high
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
---

A test that kills Mara can leave coverage only for the processes that survived. Host code also runs outside coverage. The path rules in Cargo.toml depend on test names. A rename can pass the full suite and leave a later pull request without the right checks.

Mara items are ADR-NX-RUST-TASKS and ADR-CI-CHECKS. See mara-fy3pm1, .github/workflows/coverage.yml and .github/workflows/checks.yml.

- [ ] Add a repeatable check of the actual selection for a narrow production edit with a compatible baseline. Compare the selected and executed case identities with independent expectations for the affected hosts and signal interruptions. The audit found ten host and eight interruption tests.
- [ ] Show that the check detects a missing rule match in a disposable copy. Verify that missing or incompatible coverage still runs the affected projects' full suites for the selected profile.
- [ ] Keep full runs on main and the existing coverage tool. Keep instrumentation off the normal pull request path.
