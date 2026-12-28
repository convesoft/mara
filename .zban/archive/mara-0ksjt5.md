---
title: Run mara without Nx and nx-rust
status: done
type: task
priority: high
related:
  - mara-htz8sy
created_at: 2026-12-28T08:36:07Z
closed_at: 2026-12-28T09:36:00Z
---

Goal: `dev.toml` calls Cargo, TypeScript, oxlint, oxfmt and Vitest directly across four `dev.toml` files (root, `crates`, `packages/mara-npm`, `souffle`), and `mara` no longer has Nx or `@convesoft/nx-rust`.

Mara items: `ADR-NX-RUST-TASKS`, `ADR-DEV-COMMANDS`, `ADR-CI-CHECKS`, `ADR-TEST-EVIDENCE`.

Approved plan (`convesoft/dev` `dev-5e2vdh`):
- Move Soufflé build scripts, patches and cache test into `souffle/` and add `souffle/dev.toml` (`native`, `wasm`).
- Add `crates/dev.toml` (`checks`, `lint`, `test`, `test --variant affected`, `addon`, `wasm`, `browser`, plus build/performance variants as needed).
- Expand `packages/mara-npm/dev.toml` (`checks`, `types`, `test`, plus `pack-dispatcher`, `pack-native`, `verify-install` calling the existing scripts, keeping `publish` independent of packing).
- Update root `dev.toml` (`checks`, `format`, `lint-js`, `assumptions`, `setup`, `doctor`, `build`, `evidence`, `checks --variant performance`).
- Switch affected test selection to `cargo-affected` directly, verify path rules (fixtures/templates/hosts/signals), and compare selected tests against `nx-rust` on ~20 past changes before removing `nx-rust`.
- Update `scripts/test-evidence.mjs`, `.github/workflows/` (`ci.yml`, `checks.yml`, `coverage.yml`, `performance.yml`, `release.yml`), and `scripts/refresh-coverage-baseline.sh` to remove all Nx and `nx-rust` calls and read nextest JUnit output directly.
- Remove `nx`, `@nx/*`, `@convesoft/nx-rust`, `nx.json`, `project.json` files, and Nx metadata in `Cargo.toml`.
- Update Mara docs, ADRs, `AGENTS.md`, and `README.md` so nothing calls Nx or `nx-rust`.

Tasks:
- [x] Compare `cargo-affected` vs `nx-rust` test selection on ~20 past changes and verify path rules
- [x] Move Soufflé scripts/patches into `souffle/` and declare the four `dev.toml` files
- [x] Replace Nx calls in workflows, `scripts/test-evidence.mjs`, `scripts/refresh-coverage-baseline.sh`, and package scripts
- [x] Remove Nx and `nx-rust` dependencies, configs, and docs references
- [x] Verify test counts match Step 1, pass `dev checks`, independent thermo-nuclear-review, merge to `main`, and pass `main` CI + `release.yml` dry run

## Proof & Notes

- Proof command: `dev checks` (49s wall time, down from 95s baseline / 69s after Step 1) — PASS: 1,107 nextest passed (26 skipped), 0 doctests, 219 Vitest passed across 16 files (exact match with Step 1). Additional checks passed: `dev evidence mara-npm` (219 cases, 49 linked tests pass, 0 unmatched), `dev check --root --variant assumptions` (0 errors, 0 warnings; `zban check` clean), `dev wasm-check`, `PATH="$PWD/node_modules/.bin:$PATH" dev doctor`, `dev release plan --pre rc`, `mara project fix`, `mara schema validate`, `mara project validate`, and full `verification-snapshot` comparison vs `745fcb3b` (0 lost tests or `@mara` links).
- Test-selection comparison (`nx-rust` vs `cargo-affected`, 24 cases: 20 real reversible commits + 4 synthetic non-Rust edits): 13 pure-Rust commits matched 100%; 2 non-Rust commits (`0fab38ba`, `e6697671`) and 4 synthetic edits (`crates/mara/templates/lean/config.toml`, `queries/rust/markers.scm`, `crates/mara/src/cli/guide.md`, `crates/mara/tests/fixtures/results/blood.json`) missed tests without path rules and matched 100% (all 1,107 selected) with the added `[[workspace.metadata.affected.rule]]` `all()` rule in `Cargo.toml`; the remaining 5 commits (`1647e40a`, `de04e6e5`, `6b1c7447`, `33b31e79`, `2231e296`) touched JS/TS/workflow files where `nx-rust` conservatively widened all `mara`+`mara-in-process` tests (874) while only `mara::hosts` and `packages/mara-npm` Vitest read them. Zero unexplained misses.
- `skipDependencyCoverage` benchmark (`mara::code`, 106 tests, `NEXTEST_TEST_THREADS=8`): without wrapper 122s total / 152,165 ranges / 109M `coverage.db`; with lightweight `RUSTC_WRAPPER` in `scripts/collect-coverage.sh` 56s total (5.8x faster test+extract) / 93,300 ranges / 60M `coverage.db`.
- Approaches ruled out: dropping the dependency-skipping `RUSTC_WRAPPER` (5.8x slower test+extract and 82% larger `coverage.db`); declaring `[task.test.variant.evidence]` at root without a root `[task.test]` (disallowed by `dev` 0.5.0 `REQ-VARIANT-ONLY` / `REQ-PROJECT-VARIANT`, so `dev evidence` is a root task); calling bare `oxfmt`/`oxlint`/`tsc`/`vitest`/`zban` in `dev.toml` without `pnpm exec` (fails locally because `dev` 0.5.0 does not add `node_modules/.bin` to `PATH`).
- Touched Mara IDs: `ADR-NX-RUST-TASKS` (retired), `ADR-DEV-COMMANDS` (supersedes `ADR-NX-RUST-TASKS`), `ADR-HAKARI-FEATURES`, `ADR-VITEST-TYPESCRIPT`, `ADR-SHARED-SOUFFLE-PATCH`, `ADR-SOUFFLE-USER-CACHE`, `ADR-TEST-EVIDENCE`.
