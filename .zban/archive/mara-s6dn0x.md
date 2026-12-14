---
title: The local checks do not check the formatting of JS files
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-svq540
created_at: 2026-11-22T21:39:15Z
closed_at: 2026-12-13T20:05:32Z
---

Goal: `pnpm run checks` fails when a JS file under `packages/` is not formatted by oxfmt.

Context: oxfmt is configured (`.oxfmtrc.json`), but no Nx target runs it: `checks` runs `fmt-check` (inferred by nx-rust for crates only), `lint` (oxlint, inferred by `@nx/oxlint` for `packages/mara-npm` too), `test`, `validate` and `zban-check`. mara-svq540 added the first JS files (`packages/mara-npm`) and formatted them by hand with `pnpm exec oxfmt`. Adding a check needs the maintainer's approval (AGENTS.md, "Engineering") and an entry in ADR-NX-RUST-TASKS's table.

- [ ] The maintainer decides whether JS formatting is a local check, and through which target
- [ ] If so, the target exists, is cached with its inputs declared, and `checks` runs it

## Reasons for Cancelling

Consolidated into mara-dt2aez. Keep the decision on JS formatting separate from nextest fixes. Only add an oxfmt check with its cache inputs if the maintainer approves. The destination tracks the unresolved checks.
