---
title: Decide whether coverage of the Node addon is worth selecting host tests by
status: cancelled
type: task
priority: deferred
tags:
  - deferred
related:
  - mara-9txztx
discovered_from: mara-848c1a
created_at: 2026-12-25T10:46:35Z
closed_at: 2026-12-25T11:06:11Z
---

Goal: a recorded decision whether Mara selects any `mara::hosts` test by the coverage of the Node addon instead of by path, once a collector can read that coverage.

Mara items: ADR-NX-RUST-TASKS, ADR-CI-CHECKS. The maintainer asked for this issue on 2026-12-25. An independent review of pull request #297 then showed that the gain is much smaller than the issue first claimed, so it asks for a decision and plans no change.

Waits for a Ripple release that collects coverage from a `cdylib` that a host other than Rust loads. Ripple is the successor of cargo-affected, in the repository `convesoft/ripple`. Its issues for this were requested on 2026-12-25 and have no IDs here yet. Until then this issue stays a draft.

## Context

- Coverage does not see code that runs inside Node. The first rule in `[[workspace.metadata.affected.rule]]` of `Cargo.toml` therefore selects all of `mara::hosts`, 10 tests, for any change to the sources of the engine, of `mara`, of the addon, of the WebAssembly module or of the npm and browser packages. Those 10 tests took 244 to 279 s of summed test time on x64 in the collections of 2026-12-25.
- `scripts/coverage-artifacts.sh` links the uninstrumented `target/debug/libmara_node.so` beside the instrumented `mara` on purpose, and the host tests pass it to Node as `MARA_NODE_ADDON` (`crates/mara/tests/hosts/node.rs`).
- cargo-affected at `c21ef98` cannot do this: `non_test_executables` in its `src/collect.rs` keeps only nextest's `bin-exe` entries and says that libraries "aren't covered here". Its instrumented build does not emit the addon either, because `mara-node` is `cdylib` only and no Rust target links it.
- Ripple at `cf30664` already maps the hits of shared libraries by build ID (ADR-BUILD-IDS there), tested for a `dylib` that a Rust program links. It does not build a `cdylib` that nothing links, and marks an attempt incomplete when a profile names a build ID it did not build.
- The host tests already pass `LLVM_PROFILE_FILE` to the processes they start (`crates/mara/tests/hosts/fixtures.rs`).
- Not known: whether the Vitest worker that loads the addon ends normally and so writes a profile.

## Which host tests addon coverage could select

Of the 10 tests, coverage of the addon can replace the path rule for one at most:

| Tests | Why the path rule stays |
| --- | --- |
| The six `browser_*` tests | They run the WebAssembly module in Chromium, which reports no coverage. |
| `library_parity` | It also starts Chromium and loads the browser package (`crates/mara/tests/hosts/node/library/parity.test.ts`). |
| `library_daemon` | It ends daemons with `SIGKILL` (`daemon.test.ts`), and a killed `mara` writes no profile. |
| `library_types` | It checks TypeScript types and never loads the addon, so it depends on the TypeScript inputs only. |
| `library_timing` | Not established. It runs an evaluation to its time limit in the addon and through a daemon, and tests how the addon leaves Node's signals, so whether every process it starts writes a profile is open. It took 5 s on x64 in run 51754206249, of 244 s for the binary. |

So the saving on an engine edit is about 5 s of test time at most, against an instrumented build of the addon in every collection.

## Tasks

- [ ] Name the Ripple release and its issues here.
- [ ] Confirm the table by reading the four `library/*.test.ts` files at that time, and measure `library_timing` and `library_types` on both architectures.
- [ ] Decide with the maintainer: cancel this issue with the reasons, or file the change for the tests that gain.

## Not in scope

- Coverage of the WebAssembly module in a browser. Stable Rust has no profiling runtime for `wasm32-unknown-unknown`.
- The rule for tests that end a `mara` by a signal, which waits for Ripple's `rpl-ybj4e8`.

## Reasons for Cancelling

The maintainer cancelled this on 2026-12-25, on the recommendation recorded above. Coverage of the Node addon could replace the path rule for `library_timing` at most, which is about 5 s of the 244 s of `mara::hosts` on x64, and every collection would pay for an instrumented build of the addon. The other nine host tests keep the rule whatever the collector reads: six run WebAssembly in Chromium, `library_parity` starts Chromium too, `library_daemon` ends daemons with `SIGKILL`, and `library_types` never loads the addon.

The three tasks stay unchecked: no Ripple release was named, the table was not confirmed a second time, and the decision is this cancellation. The maintainer settled the Ripple side separately on the same day.

Ruled out with it: narrowing the host rule to the `browser_*` tests, and requiring engine ranges for every `library_*` test. Reopen only if host tests are added that reach the engine through the addon alone.
