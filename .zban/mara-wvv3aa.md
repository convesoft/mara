---
title: Hold the compiler options of the two Vitest projects once
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:31Z
---

`packages/mara-npm/tests/tsconfig.json` and `crates/mara/tests/hosts/node/tsconfig.json` repeat nine compiler options, among them `module`, `moduleResolution` and `allowImportingTsExtensions`. A change to one can miss the other. No defect is known to come from it.

Compare them with `diff packages/mara-npm/tests/tsconfig.json crates/mara/tests/hosts/node/tsconfig.json`.

The cleanup left this out because a shared file changes what invalidates the cache of the type checks. Both `typecheck` targets list their inputs by name: `packages/mara-npm/project.json` near line 56 and `crates/mara/Cargo.toml` near line 100. Both name `tsconfig.base.json`. A new shared file that is missing there would leave a stale result in the cache.

See ADR-VITEST-TYPESCRIPT and ADR-NX-RUST-TASKS in [decisions](../docs/decisions.mara.md).

Checked: compared at `ac3da879`.

- [ ] One file holds the shared options, and each project adds only its own
- [ ] The file is an input of both `typecheck` targets, and an edit of it reruns both
- [ ] `tsc --showConfig` gives the same options for each project before and after
