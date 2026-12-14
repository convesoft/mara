---
title: "What merges no longer check since the release runs only by dispatch: the release build and the packing"
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-a3aq0n
created_at: 2026-11-23T11:16:47Z
closed_at: 2026-12-13T20:05:32Z
---

Goal: decide whether anything of the release's verification should run before a release is dispatched, and build only that.

Context: decided by the maintainer on 2026-11-23: the release workflow starts only by a manual dispatch, as nx-rust's ("Can we have it manual as in nx-rust? and come back with enhancements later?"); a dry run on every push and on pull requests that change release inputs cost about 30 minutes on four runners per run, queued per ref (`ADR-DISPATCHED-RELEASE`). Since mara-mknkec, CI runs `pnpm run checks` on `ubuntu-22.04` and `ubuntu-22.04-arm`, the release's build images, on every pull request and push to `main`, and the release runs no checks of its own (`ADR-CI-CHECKS`). What only the release's dry run exercises: the release build (`mara:build:release` and Soufflé from source), the packing, the install verification and the `GLIBC_` floor. A break of any of these now shows at the dry dispatch before a release.

- [ ] The maintainer chooses: nothing more (the dry dispatch is enough), or a dry run on pull requests that change release inputs only

## Reasons for Cancelling

Consolidated into mara-w8zr8m. Keep dispatch manual unless the maintainer requests a dry run for pull requests that touch release inputs. Record the cost and remaining packaging coverage. The destination tracks the unresolved checks.
