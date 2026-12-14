---
title: Limit the stable 0.4.0 native packages to Linux x64 and arm64
status: in-progress
type: task
related:
  - mara-ag4ees
created_at: 2026-12-14T20:09:54Z
---

The maintainer chose to ship Linux glibc x64 and arm64 first. Defer macOS arm64 to a later release without changing the Node minimum.

- [ ] Update ADR-KEEP-PLATFORMS-AND-NODE and the installation guidance for REQ-RUN-WITHOUT-TOOLCHAIN and ADR-SCRIPT-FREE-NPM-PACKAGES.
- [ ] Remove the macOS task from the stable release dependencies and epic. Keep all seven tasks for a later release.
- [ ] Check the release graph, package list, launcher, CI and release matrix against the decision. Run the repository checks.
