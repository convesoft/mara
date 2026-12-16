---
title: Set the workspace version to 0.4.0
status: done
type: task
parent: mara-qzp1gd
related:
  - mara-a4m588
created_at: 2026-12-16T09:33:43Z
closed_at: 2026-12-16T09:41:35Z
---

Prepare the stable version for the package rehearsal in mara-a4m588. Follow ADR-DISPATCHED-RELEASE and the release workflow in docs/distribution.mara.md. The CLI version contract appears in docs/hosts.mara.md under Operations alongside REQ-CLI-MCP-PARITY.

- [x] Set the workspace version to `0.4.0` and update only the six member versions in Cargo.lock in the same commit.
- [x] Verify locked Cargo metadata, the CLI version and the package names and versions from the release helper.
- [x] Run the local checks. Leave the hosted dry run and grammar verification on the merged commit to mara-a4m588.

## Summary of Changes

- Set `workspace.package.version` to `0.4.0`. After `cargo update --workspace --offline`, a byte comparison against the base confirmed that only the six member versions changed in Cargo.lock.
- `cargo metadata --locked --format-version 1` reported all six members at `0.4.0`. The worktree CLI printed `mara 0.4.0` and exited 0.
- `workspace()` and `releasePackages()` returned version `0.4.0` and matching tarball names for `@convesoft/mara`, `@convesoft/mara-linux-x64-gnu` and `@convesoft/mara-linux-arm64-gnu`.
- Project fix found nothing to change. Schema and project validation reported zero errors and warnings. All 122 enforcement rows had the required proof or required none.
- `zban check`, `pnpm run checks:fast` and `berth --exclusive pnpm run checks` passed. The performance suite passed 43 tests and skipped four.

## Decisions made

- None.
