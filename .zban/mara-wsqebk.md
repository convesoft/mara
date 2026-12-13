---
title: Run the native Mara CLI in place of its npm dispatcher
status: in-progress
type: task
related:
  - mara-qzp1gd
created_at: 2026-12-13T13:19:08Z
---

The maintainer approved raising the npm package minimum to Node 26.1.0 and using only process.execve() in the dispatcher.

- [ ] Align ADR-KEEP-PLATFORMS-AND-NODE, DES-PACKAGES, DES-CI-WORKFLOW, VER-HOST-COMPARISON and VER-NODE-LIBRARY with the new minimum.
- [ ] Replace the dispatcher process and verify the installed CLI under VER-INSTALL-WITHOUT-TOOLCHAIN.
