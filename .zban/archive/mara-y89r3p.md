---
title: Limit the stable 0.4.0 native packages to Linux x64 and arm64
status: done
type: task
related:
  - mara-ag4ees
created_at: 2026-12-14T20:09:54Z
closed_at: 2026-12-14T20:40:12Z
---

The maintainer chose to ship Linux glibc x64 and arm64 first. Defer macOS arm64 to a later release without changing the Node minimum.

- [x] Update ADR-KEEP-PLATFORMS-AND-NODE and the installation guidance for REQ-RUN-WITHOUT-TOOLCHAIN and ADR-SCRIPT-FREE-NPM-PACKAGES.
- [x] Remove the macOS task from the stable release dependencies and epic. Keep all seven tasks for a later release.
- [x] Check the release graph, package list, launcher, CI and release matrix against the decision. Run the repository checks.

## Decisions made

- The maintainer chose Linux x64 and arm64 with glibc for stable 0.4.0. ADR-KEEP-PLATFORMS-AND-NODE keeps Node 26.1.0 and defers macOS arm64 without naming a release.
- List a native package in the distribution table when its first release is known. The deferred macOS install check uses the staged version.

## Summary of changes

Updated the installation guidance and stable registry checks. Removed mara-ag4ees from the release epic and the blockers of mara-chjvk9. It keeps all seven tasks and its existing prerequisites.

Compared the package table with the launcher, CI and both release matrices. Mara project fix found nothing to repair. Schema and project validation, zban check, pnpm run checks:fast and pnpm run checks passed. The enforcement map and links show the install verifier covers REQ-RUN-WITHOUT-TOOLCHAIN.
