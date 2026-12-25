---
title: Load the shell grammar well within its limit in debug builds
status: done
type: bug
discovered_from: mara-qaytfg
created_at: 2026-12-23T16:08:43Z
closed_at: 2026-12-25T12:03:07Z
---

A debug build of Mara needs about 9 s of CPU time to load tree-sitter-bash 0.25.1. The load limit is 10 s of wall time. On a busy machine the load misses the limit, Mara falls back to the basic level and the tests of the shell grammar fail. A release build loads it in 0.7 s, so users are not affected.

Measured on 2026-12-23 on 8 cores with a load average of about 11, with one `.sh` file and `relation list`: 10.1 s and `unavailable-grammar` in every run, 8.5 to 9.3 s of it CPU time. The builds of `be730d9` and `32579cd` gave the same result. `results::a_real_bats_report_gives_each_contract_the_results_of_its_own_tests` failed for this reason in two full local runs and passed in an earlier one. CI passes.

- [x] Find what takes the time in a debug build. Unoptimized dependencies that compile the WebAssembly module are the likely cause, which a profile must confirm.
- [x] Make the load take a small part of the limit in debug builds, for example by building those dependencies with optimization. Do not raise the limit or change the tests.

## Summary of Changes

`Cargo.toml` builds third-party dependencies with `opt-level = 2` in the dev profile. The keys of the Cargo caches in `checks.yml` and `coverage.yml` now include `Cargo.toml`, because an exact hit on the old key would restore the unoptimized builds on every run and never save new ones. ADR-NX-RUST-TASKS records both.

Cause: the change touches nothing but the build of the dependencies and removes nine tenths of the CPU time, so their unoptimized code is what took it. Optimizing only the 25 crates of the grammar compiler gave the same time. No sampling profiler was available.

- `code declarations::each_bats_test_is_one_row_with_the_lines_of_its_body_and_its_markers`, 8 alternating runs per side: median 9.5 s of CPU before, 0.88 s after.
- Whole `mara` suite, one run per side on a busy machine: nextest took 79.9 s before and 40.5 s after, 779 passed on both. A later run inside `checks:fast` took 55.1 s.
- Cold build of the `mara` tests with 12 jobs, both at the same time: 50 s before, 94 s after.

Proof: `pnpm run checks:fast`, exit 0.

Ruled out: a list of 25 packages instead of `"*"`. It ran equally fast and has to be kept up to date; `cranelift-codegen` bounds the cold build either way.
