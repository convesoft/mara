---
title: Load the shell grammar well within its limit in debug builds
status: done
type: bug
discovered_from: mara-qaytfg
created_at: 2026-12-23T16:08:43Z
closed_at: 2026-12-25T11:49:36Z
---

A debug build of Mara needs about 9 s of CPU time to load tree-sitter-bash 0.25.1. The load limit is 10 s of wall time. On a busy machine the load misses the limit, Mara falls back to the basic level and the tests of the shell grammar fail. A release build loads it in 0.7 s, so users are not affected.

Measured on 2026-12-23 on 8 cores with a load average of about 11, with one `.sh` file and `relation list`: 10.1 s and `unavailable-grammar` in every run, 8.5 to 9.3 s of it CPU time. The builds of `be730d9` and `32579cd` gave the same result. `results::a_real_bats_report_gives_each_contract_the_results_of_its_own_tests` failed for this reason in two full local runs and passed in an earlier one. CI passes.

- [x] Find what takes the time in a debug build. Unoptimized dependencies that compile the WebAssembly module are the likely cause, which a profile must confirm.
- [x] Make the load take a small part of the limit in debug builds, for example by building those dependencies with optimization. Do not raise the limit or change the tests.

## Summary of Changes

`[profile.dev.package."*"] opt-level = 1` in the workspace manifest. The keys of the Cargo caches in CI rise to v2, because they do not cover the profile.

Measured on 2026-12-25 on 32 threads, with other work on the machine, so CPU time (user and system) counts more than wall time:

- One `mara relation list` that loads the shell grammar, five alternating pairs: 1.31 to 1.40 s of CPU before, 0.14 to 0.18 s after. The two binaries differ only in the optimization of dependencies, which is the confirmation of the cause. No sampling profile was taken: `perf` is not installed.
- `mara::template` at 16 threads, three alternating pairs: 424, 360 and 570 s of CPU before, 117, 175 and 148 s after.
- All 1,056 tests outside `mara::hosts`, one pair: 762 s of CPU and 96 s before, 282 s and 56 s after. All passed both times.
- The cost: a build of every test from scratch takes 593 s of CPU instead of 300 s, once per lockfile and toolchain, and `target/debug` 9.4 GB instead of 7.9 GB.

`pnpm run checks:fast` passed. Not measured: the same runs in CI, which the pull request shows.

Ruled out: raising the load limit, which the issue forbids, and a list of single crates, which would need care at each upgrade of wasmtime.
