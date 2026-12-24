---
title: A change that only the host tests can catch selects them
status: in-progress
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T13:28:38Z
---

Goal: in affected mode, a change to code that runs inside the Node addon or the browser module selects the tests of `mara::hosts`, although coverage cannot see that code run.

Context: the host tests run Mara inside Node, through the addon `libmara_node.so`, and inside a browser, through the WebAssembly module. During a coverage collection the addon is the ordinary build and WebAssembly has no such coverage, so the baseline holds only what those tests reach through the `mara` binary. An edit to `mara-engine` that only a host test would catch selects none of them. CI selects them by path today (`.github/scripts/integration-scope.sh`).

cargo-affected's input rules map changed paths to tests: `[[workspace.metadata.affected.rule]]` with `globs` and a nextest `filterset`. The pinned commit c21ef98 selects exactly the filterset's tests (max-sixty/cargo-affected#161); 0.4.1 selected whole binaries. Rules are outside the coverage fingerprint, so changing one needs no new collection. nx-rust reads `selection.selected_tests` of the report and has no rule support of its own.

- [ ] One rule selects `binary_id(=mara::hosts)` for the sources of the addon, the browser module and the packages, and for the host tests' own files
- [ ] `cargo affected status` for an edit in `crates/mara-engine/src` lists the host tests under the rule
- [ ] The same edit through `pnpm nx affected -t test` runs them
