---
title: Run the native Mara CLI in place of its npm dispatcher
status: done
type: task
related:
  - mara-qzp1gd
created_at: 2026-12-13T13:19:08Z
closed_at: 2026-12-13T13:30:26Z
---

The maintainer approved raising the npm package minimum to Node 26.1.0 and using only process.execve() in the dispatcher.

- [x] Align ADR-KEEP-PLATFORMS-AND-NODE, DES-PACKAGES, DES-CI-WORKFLOW, VER-HOST-COMPARISON and VER-NODE-LIBRARY with the new minimum.
- [x] Replace the dispatcher process and verify the installed CLI under VER-INSTALL-WITHOUT-TOOLCHAIN.

## Summary of Changes

- Updated the npm launcher, manifest, CI and release jobs, host checks and linked Mara items.
- Passed `pnpm run checks` and all 18 install cases on Node 26.1.0 and 26.15.0 with the newly packed dispatcher and published Linux x64 native package at 0.4.0-rc.2.
- Verified rejection on Node 24.19.0 and 26.0.0, and checked the native PID and termination by SIGINT, SIGTERM and SIGHUP on both supported test versions.

## Decisions made

- [ADR-KEEP-PLATFORMS-AND-NODE](../../docs/decisions.mara.md#01M7CMW6YNXSQAS7H0ATKG4GH0) records the maintainer's choice.
- [DES-PACKAGES](../../docs/distribution.mara.md#01M7BF6GWZ72PGJNA3VQNZMDC8) specifies the runtime check when npm permits installation on an older Node.
