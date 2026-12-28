---
title: Run mara without Nx and nx-rust
status: todo
type: task
priority: high
related:
  - mara-htz8sy
created_at: 2026-12-28T08:36:07Z
---

Goal: `dev.toml` calls Cargo, TypeScript, oxlint, oxfmt and Vitest directly across four `dev.toml` files (root, `crates`, `packages/mara-npm`, `souffle`), and `mara` no longer has Nx or `@convesoft/nx-rust`.

Mara items: `ADR-NX-RUST-TASKS`, `ADR-DEV-COMMANDS`, `ADR-CI-CHECKS`, `ADR-TEST-EVIDENCE`.

Approved plan (`convesoft/dev` `dev-5e2vdh`):
- Move Soufflé build scripts, patches and cache test into `souffle/` and add `souffle/dev.toml` (`native`, `wasm`).
- Add `crates/dev.toml` (`checks`, `lint`, `test`, `test --variant affected`, `addon`, `wasm`, `browser`, plus build/performance variants as needed).
- Expand `packages/mara-npm/dev.toml` (`checks`, `types`, `test`, plus `pack-dispatcher`, `pack-native`, `verify-install` calling the existing scripts, keeping `publish` independent of packing).
- Update root `dev.toml` (`checks`, `format`, `lint-js`, `assumptions`, `setup`, `doctor`, `build`, `test --variant evidence`, `checks --variant performance`).
- Switch affected test selection to `cargo-affected` directly, verify path rules (fixtures/templates/hosts/signals), and compare selected tests against `nx-rust` on ~20 past changes before removing `nx-rust`.
- Update `scripts/test-evidence.mjs`, `.github/workflows/` (`ci.yml`, `checks.yml`, `coverage.yml`, `performance.yml`, `release.yml`), and `scripts/refresh-coverage-baseline.sh` to remove all Nx and `nx-rust` calls and read nextest JUnit output directly.
- Remove `nx`, `@nx/*`, `@convesoft/nx-rust`, `nx.json`, `project.json` files, and Nx metadata in `Cargo.toml`.
- Update Mara docs, ADRs, `AGENTS.md`, and `README.md` so nothing calls Nx or `nx-rust`.

Tasks:
- [ ] Compare `cargo-affected` vs `nx-rust` test selection on ~20 past changes and verify path rules
- [ ] Move Soufflé scripts/patches into `souffle/` and declare the four `dev.toml` files
- [ ] Replace Nx calls in workflows, `scripts/test-evidence.mjs`, `scripts/refresh-coverage-baseline.sh`, and package scripts
- [ ] Remove Nx and `nx-rust` dependencies, configs, and docs references
- [ ] Verify test counts match Step 1, pass `dev checks`, independent thermo-nuclear-review, merge to `main`, and pass `main` CI + `release.yml` dry run
