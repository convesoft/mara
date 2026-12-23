---
title: Load the shell grammar well within its limit in debug builds
status: todo
type: bug
discovered_from: mara-qaytfg
created_at: 2026-12-23T16:08:43Z
---

A debug build of Mara needs about 9 s of CPU time to load tree-sitter-bash 0.25.1. The load limit is 10 s of wall time. On a busy machine the load misses the limit, Mara falls back to the basic level and the tests of the shell grammar fail. A release build loads it in 0.7 s, so users are not affected.

Measured on 2026-12-23 on 8 cores with a load average of about 11, with one `.sh` file and `relation list`: 10.1 s and `unavailable-grammar` in every run, 8.5 to 9.3 s of it CPU time. The builds of `be730d9` and `32579cd` gave the same result. `results::a_real_bats_report_gives_each_contract_the_results_of_its_own_tests` failed for this reason in two full local runs and passed in an earlier one. CI passes.

- [ ] Find what takes the time in a debug build. Unoptimized dependencies that compile the WebAssembly module are the likely cause, which a profile must confirm.
- [ ] Make the load take a small part of the limit in debug builds, for example by building those dependencies with optimization. Do not raise the limit or change the tests.
