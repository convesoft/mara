---
title: Upgrade Mara's Blood port and language support from 0.0.25 to 0.0.28
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
created_at: 2026-12-30T22:24:23Z
closed_at: 2026-12-30T23:02:20Z
---

**Outcome.** Upgrade Mara's Blood port and Blood language support from Blood 0.0.25 to official upstream 0.0.28 while preserving the Rust reference, all accepted behavioral contracts, and the Blood engine's no-host-access guarantee. Identify any compatibility problems that would affect `dev`, `zban`, or `bor` migrating independently to Blood 0.0.28.

Mara items: ADR-PORT-BASELINE, ADR-PORT-ENGINE, ADR-PORT-WORKSPACE, ADR-PORT-GRAPH, ADR-PORT-LIBRARIES, ADR-PORT-SPANS, ADR-PORT-CALLS, ADR-BLOOD-GRAMMAR, ADR-BLOOD-JSON-REPORT.

- [x] Review upstream Blood 0.0.26, 0.0.27, and 0.0.28 release notes, migrations, grammar, stdlib, and test JSON report changes
- [x] Audit `std` changes against ADR-PORT-ENGINE and update `reference/blood-engine.mjs` REVIEWED version and lists
- [x] Update compiler pin (`blood/workspace.blood`, `blood/package.lock`, CI pins/checksums, wrappers, docs)
- [x] Update Blood tree-sitter grammar, queries, fixtures, and catalog pin, plus test report reader (preserving 0.0.25 compatibility where practical and verifying missing/skipped/failed negative controls)
- [x] Migrate `blood/` workspace packages and reference scripts to pass under Blood 0.0.28 without weakening checks
- [x] Assess compatibility issues for `dev`, `zban`, and `bor`
- [x] Run `dev checks`, `dev blood check`, `dev blood test`, `dev blood build`, `dev blood release`, `dev verify blood`, `dev verify engine`, relevant reference suites, and `govern-verification` checks
- [x] Complete independent review, PR, squash auto-merge, post-merge CI, and coverage baseline refresh

## Summary of Changes

Upgraded Mara's Blood port and Blood language support from Blood 0.0.25 to upstream release 0.0.28 (`c3b7430d145ebedb7248e0b92a86780d14c8c211`) in two sequenced PRs (staging the reproducibly built 0.0.28 grammar in PR #491 at `84a3d94a32721cce64430fa0996f90c555ea08cf`, then moving compiler, grammar, catalog pin, report reader verification, engine audit, CI, reference checks, and docs together in PR 2).

- **Compiler, lockfile, and CI**: updated `blood/workspace.blood` to `0.0.28`, locked `pkg/graph` and `pkg/regex` in `blood/package.lock` to `v0.0.28` (`c3b7430d`), updated `.github/actions/install-blood/action.yml` pins and Linux x64/arm64 SHA-256 sums, updated `reference/blood.mjs` and `packages/mara-npm/tests/blood-project.ts` (selecting `BLOOD_TOOLCHAIN=0.0.28` while keeping `~/.blood/default` on `0.0.25`).
- **Stdlib audit (`ADR-PORT-ENGINE`)**: audited `v0.0.25..v0.0.28` `std/` changes, verified `std.json_decode_body` (`std/meta/json.blood:874`) only branches on `std.os.target()` to choose inline vs out-of-line `skip_ws` with identical output, added `"std.json_decode_body"` to `SAME_ANSWER`, and bumped `REVIEWED` to `"0.0.28"` in `reference/blood-engine.mjs`.
- **Blood grammar and catalog (`ADR-BLOOD-GRAMMAR`)**: rebuilt `tree-sitter-blood.wasm` from `v0.0.28` with `tree-sitter 0.26.9` (`--abi 15`; reproducible SHA-256 `c8e06980c6d589b63356779f573a586c1e7e6eb2efa2cc7d17d444605f5d4f3b`; parses 6,795 of 6,800 Blood 0.0.28 files cleanly), promoted it over the 0.0.24 fixture, pinned `catalog.toml` to `84a3d94a32721cce64430fa0996f90c555ea08cf` (`blake3:b44054db880db3d1110f9061bdd4812ddf6844dd94ba415d160e36657c02fba2`) with the 0.0.24 checksum moved to `superseded`, updated `scripts/build-grammar.sh`, `crates/mara/tests/support/grammars.rs`, and `crates/mara/tests/fixtures/grammars/README.md`, and extended `reference/digest.mjs` to verify superseded grammar fixture pins in git history.
- **Report reader and blood-evidence compatibility (`ADR-BLOOD-JSON-REPORT`, `ADR-PORT-REPORTS`)**: verified Blood 0.0.28's `blood test --json` adds `choices[].path` while `exclusions[]` still omit paths, keeping `--source` required and preserving full compatibility with 0.0.24/0.0.25 reports; added Blood 0.0.28 discovery (`has ${x} brace`), `choices[].path`, zero-match refusal, and missing/skipped/failed negative-control tests; updated `scripts/blood-checks.mjs` for Blood 0.0.26+ plan-only `test --list` (`cone: ""`) while still requiring non-empty executed cones and enforcing cone equality when `--list` provides one; updated `blood-evidence.test.ts` for Blood 0.0.26+'s foreign `--db` rejection (#8272).
- **Cross-project assessment (`dev`, `zban`, `bor`)**: `dev` and `zban` are already pinned to Blood 0.0.28; `bor` (0.0.25) passed `blood check`, `blood lint` (0 findings), all 59 host tests, and `BLOOD_CPU=-mgeneral-regs-only` staticlib builds with zero SIMD instructions on a disposable copy (needs `dev verify boot` and `dev verify ownership` in its own PR). All three pin the 0.0.24 Blood grammar in `.mara/config.toml` and will receive a non-fatal `outdated-pin` warning after upgrading Mara until `mara code update blood` runs (or `keep_pins = true` is set).

### Verification

- `dev checks`: PASS (1,112 Rust nextest tests, 266/266 Vitest tests across 18 files, format, lint, types, addon, wasm, browser, assumptions: `valid: 0 errors, 0 warnings`, `zban check`: no problems).
- `dev blood check`, `dev blood test` (448/448 passed, incl. `mara/sandbox`), `dev blood build`, `dev blood release`: PASS.
- `dev verify blood`: PASS (141/141 checks).
- `dev verify engine`: PASS (87/87 checks).
- Blood-vs-Rust reference suites (`cycles`, `predicates`, `unicode`, `digest`, `json`, `toml`, `markdown`, `blood-cli`, `mcp`, `daemon`): ALL PASS (10/10 suites, including 101/101 `digest` checks).
- Live GitHub `mara code add blood` + real Blood 0.0.28 `blood test --json` + `mara results read --reporter blood` + `test-results`: PASS (passing and `${x}` title -> `pass`, failing -> `fail`, `@skip` and `std.test.skip` -> `skipped`, unrun -> `not_run`, zero-match `-k` -> refused).
- `govern-verification` (`verification-changes` / `test-changes` vs `origin/main`): complete, 0 lost checks, +2 tests (1,328 -> 1,330).

### Ruled-out approaches

- Putting a PR-branch commit SHA in `catalog.toml` was ruled out because GitHub squash-merge orphans branch SHAs and `release.yml` fetches raw GitHub URLs from `main`; staging the built 0.0.28 grammar on `main` first (PR #491) keeps `catalog.toml` pointing to an immutable `main` commit while moving compiler, grammar, and report reader together in PR 2.
- Dropping `--source` in `blood.rs` in favor of `choices[].path` was ruled out because `exclusions[]` still lack paths, `choices[].path` lacks line numbers needed to disambiguate duplicate titles across namespaces in one file, and dropping `--source` would break 0.0.25 report compatibility.

Mara items: ADR-PORT-BASELINE, ADR-PORT-ENGINE, ADR-PORT-WORKSPACE, ADR-PORT-GRAPH, ADR-PORT-LIBRARIES, ADR-PORT-CALLS, ADR-PORT-PREDICATES, ADR-PORT-REPORTS, ADR-BLOOD-GRAMMAR, ADR-BLOOD-JSON-REPORT.
