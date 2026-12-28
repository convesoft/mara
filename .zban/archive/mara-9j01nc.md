---
title: Bump dev to 0.5.1 and align dev.toml and docs
status: done
type: task
created_at: 2026-12-28T10:15:48Z
closed_at: 2026-12-28T10:19:00Z
---

Goal: raise `@convesoft/dev`, `@convesoft/dev-cargo`, and `@convesoft/dev-npm` from `0.5.0` to `0.5.1` everywhere they are pinned (including `pnpm-workspace.yaml` `minimumReleaseAgeExclude` and `pnpm-lock.yaml`), and align `dev.toml`, `crates/dev.toml`, `AGENTS.md`, `docs/distribution.mara.md`, and `ADR-DEV-COMMANDS` with the updated `set-up-project-commands` skill for `dev` 0.5.1.

Mara items: `ADR-DEV-COMMANDS`.

Tasks:
- [x] Bump `@convesoft/dev`, `@convesoft/dev-cargo`, and `@convesoft/dev-npm` to `0.5.1` in `package.json`, `pnpm-workspace.yaml`, and `pnpm-lock.yaml`
- [x] Compare `dev.toml` files, `AGENTS.md`, and `docs/distribution.mara.md` with `set-up-project-commands` (0.5.1) and fix inaccuracies
- [x] Verify `DEV_BASE` is not declared in any `env` and document that `cargo-affected` ignores `--base` and `DEV_BASE` inside `crates/`
- [x] Pass `dev checks` under `dev` 0.5.1, independent review, and merge to `main`

## Proof & Notes

- Proof command: `PATH="$PWD/node_modules/.bin:$PATH" dev checks` under `dev 0.5.1` (44s wall time) — PASS: 1,107 nextest passed (26 skipped), 0 doctests, 219 Vitest passed (16 files). Also verified `pnpm install --frozen-lockfile`, `PATH="$PWD/node_modules/.bin:$PATH" dev doctor`, `PATH="$PWD/node_modules/.bin:$PATH" dev test --project crates -- --test version` (2 passed), `PATH="$PWD/node_modules/.bin:$PATH" dev test --changed --base HEAD --variant affected --plan` (confirms `DEV_BASE` set by `dev` 0.5.1), `mara project fix`, `mara schema validate`, `mara project validate`, and `wc -l AGENTS.md` (99 lines).
- Approaches ruled out: forwarding `DEV_BASE` to `cargo affected run` (unneeded and unsupported because `cargo-affected` takes no base commit flag and diffs against the commit stored in `target/affected/coverage.db`); keeping `cargo-affected` in `[doctor] programs` (`set-up-project-commands` limits `[doctor] programs` to tools required by `dev setup`, `dev build`, and `dev checks`); documenting `-p mara` alongside `--workspace` in `dev test --project crates` (`--workspace` takes precedence over `-p` in Cargo/nextest, so `-- --test <suite>` is accurate).
- Touched Mara IDs: `ADR-DEV-COMMANDS`.
