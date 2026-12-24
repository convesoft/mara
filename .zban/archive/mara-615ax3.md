---
title: A change that only the host tests can catch selects them
status: done
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T13:28:38Z
closed_at: 2026-12-24T14:02:32Z
---

Goal: in affected mode, a change to code that runs inside the Node addon or the browser module selects the tests of `mara::hosts`, although coverage cannot see that code run.

Context: the host tests run Mara inside Node, through the addon `libmara_node.so`, and inside a browser, through the WebAssembly module. During a coverage collection the addon is the ordinary build and WebAssembly has no such coverage, so the baseline holds only what those tests reach through the `mara` binary. An edit to `mara-engine` that only a host test would catch selects none of them. CI selects them by path today (`.github/scripts/integration-scope.sh`).

cargo-affected's input rules map changed paths to tests: `[[workspace.metadata.affected.rule]]` with `globs` and a nextest `filterset`. The pinned commit c21ef98 selects exactly the filterset's tests (max-sixty/cargo-affected#161); 0.4.1 selected whole binaries. Rules are outside the coverage fingerprint, so changing one needs no new collection. nx-rust reads `selection.selected_tests` of the report and has no rule support of its own.

- [x] One rule selects `binary_id(=mara::hosts)` for the sources of the addon, the browser module and the packages, and for the host tests' own files
- [x] `cargo affected status` for an edit in `crates/mara-engine/src` lists the host tests under the rule
- [x] The same edit through `pnpm nx affected -t test` runs them

## Summary of Changes

One `[[workspace.metadata.affected.rule]]` in `Cargo.toml` selects `binary_id(=mara::hosts)` for a change under `crates/mara-engine/src`, `crates/mara/src`, `crates/mara-node`, `crates/mara-wasm`, `crates/mara/tests/hosts`, `packages/mara-browser` or `packages/mara-npm`, and for a change to the scripts and patches that build Soufflé (`scripts/*souffle*`), the browser's module among them.

Checks, with cargo-affected at c21ef98, @convesoft/nx-rust 1.0.0-rc.4 and a baseline collected at the commit that holds the rule:
- `cargo affected status` for a one-line edit in `crates/mara-engine/src/relink.rs` selects 50 tests: the 40 that coverage selects and the 10 of `mara::hosts`, 9 of them under `config_rule` alone.
- `nx run mara:test` in affected mode for the same edit reports 47 tests of `mara` that cargo-affected selected, against 37 without the rule, and the 10 host tests ran and passed. nx-rust 1.0.0-rc.4 also adds every integration test of `mara` (nxr-fx8mkg), so the count shows that the rule's tests pass through, not that fewer tests ran.
- `pnpm run checks:fast` exits 0.

Consequences: every edit to the engine or the CLI now selects the 10 host tests, which took 33 s in the instrumented run. nx-rust runs every test of a crate while `Cargo.toml` differs from the baseline's commit, so a changed rule takes effect after the next collection.
