---
title: Select the Node host tests by the coverage of the addon
status: draft
type: task
priority: deferred
tags:
  - deferred
related:
  - mara-9txztx
discovered_from: mara-848c1a
created_at: 2026-12-25T10:46:35Z
---

Goal: an edit under `crates/mara-engine/src/` or `crates/mara/src/` selects a `library_*` test of `mara::hosts` only when that test reached the edited code through the Node addon. The `browser_*` tests and the TypeScript inputs stay on a path rule.

Mara items: ADR-NX-RUST-TASKS, ADR-CI-CHECKS. The maintainer asked for this issue on 2026-12-25.

Waits for a Ripple release that collects coverage from a `cdylib` that a host other than Rust loads. Ripple is the successor of cargo-affected, in the repository `convesoft/ripple`. Its issues for this were requested on 2026-12-25 and have no IDs here yet. Until then this issue stays a draft.

## Context

- Coverage does not see code that runs inside Node. The first rule in `[[workspace.metadata.affected.rule]]` of `Cargo.toml` therefore selects all of `mara::hosts`, 10 tests, for any change to the sources of the engine, of `mara`, of the addon, of the WebAssembly module or of the npm and browser packages. Those 10 tests took 244 to 279 s of summed test time on x64 in the collections of 2026-12-25.
- `scripts/coverage-artifacts.sh` links the uninstrumented `target/debug/libmara_node.so` beside the instrumented `mara` on purpose, and the host tests pass it to Node as `MARA_NODE_ADDON` (`crates/mara/tests/hosts/node.rs`).
- cargo-affected at `c21ef98` cannot do this: `non_test_executables` in its `src/collect.rs` keeps only nextest's `bin-exe` entries and says that libraries "aren't covered here". Its instrumented build does not emit the addon either, because `mara-node` is `cdylib` only and no Rust target links it.
- Ripple at `cf30664` already maps the hits of shared libraries by build ID (ADR-BUILD-IDS there), tested for a `dylib` that a Rust program links. It does not build a `cdylib` that nothing links, and marks an attempt incomplete when a profile names a build ID it did not build.
- The host tests already pass `LLVM_PROFILE_FILE` to the processes they start (`crates/mara/tests/hosts/fixtures.rs`).
- Not known: whether the Vitest worker that loads the addon ends normally and so writes a profile. Ripple's investigation is to answer that.

## Tasks

- [ ] Name the Ripple release and its issues here, and make this issue `todo`.
- [ ] Link the addon of the instrumented build in `scripts/coverage-artifacts.sh`, or take its path from Ripple.
- [ ] Split the host rule in `Cargo.toml`: keep the paths of the engine and of `mara` only for the `browser_*` tests, and keep the TypeScript, addon-build and Soufflé paths for all host tests.
- [ ] Shorten the list in `scripts/check-coverage-selection.sh` to the tests that a rule still selects, and add a case that an engine edit outside what a `library_*` test reaches does not run it.
- [ ] Update `docs/distribution.mara.md` ("Continuous integration") and the comments of the rule.
- [ ] Prove on both architectures: a full collection stores engine ranges for the `library_*` tests, and an affected run after a narrow engine edit runs fewer than all 10 host tests.

## Not in scope

- Coverage of the WebAssembly module in a browser. Stable Rust has no profiling runtime for `wasm32-unknown-unknown`.
- The rule for tests that end a `mara` by a signal, which waits for Ripple's `rpl-ybj4e8`.
