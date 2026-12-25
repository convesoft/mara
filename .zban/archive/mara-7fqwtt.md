---
title: Share the repeated helpers inside the performance suite
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:58:47Z
closed_at: 2026-12-25T20:24:09Z
---

The performance suite of `mara` holds each repeated piece of its test code once, and it measures exactly what it measures today.

The unit is `merge:mara-tests/performance` of the slop audit, 19 findings in 13 files of `crates/mara/tests/performance`. It follows mara-pytzms (corpora) and mara-0wynre (requests and daemons). No limit, growth bound, size or repeat count changes. The tests verify REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.

## Tasks

- [x] Merge the duplicates into the helper that already exists beside them
- [x] Show that every request and its work counts are the same before and after, and that the corpora are too
- [x] Show that a named test fails when a step of each shared helper breaks
- [x] Pass the full checks, both `wasm32` checks and the performance test, with the same tests run

## Summary of Changes

The duplicates are gone, 88 lines net. Each merge, and where two copies differed:

- **Starting and finishing `mara`.** `cli::run_any` and `mcp::session` share `cli::Process`. The environment, the thread that reads stderr and the wait that counts CPU time are the same. A session that writes no stats line now fails with the arguments and the output, as the CLI's run did, not with an empty line. The panics of both say `mara`.
- **Corpora.** Seven more tests call `scaling::corpora`, which replaces six copies of its loop. Same sizes, order and seed, a new corpus per call.
- **Warm `get`.** Both tests in `code_get.rs` run in one `Session` fixture. The document test ignored the exit status of its setup requests (`daemon start`, `daemon status`, two `get`, `daemon stop`). They must now exit 0, as in the code test. The code test still ignores the status of its `project validate`. No new test covers this, because it is a stricter assertion inside a test fixture.
- **Daemon of the scaling test.** It uses `daemon::Runtime` and asks for the status with `idle_period::mara`. The prefix of its directory changes from `mara-scale-` to `mara-run-`.
- **Small helpers.** `cpu_time::read`, `Written::distinct`, `code_get::addresses` and `code_add::temporary` each replace a copy. `scaling.rs` judges the medians that its failure message prints.

Skipped: `mara-tests-25/f7`. The second `HOME` and the optional argument are already gone from `main`.

Proof:

- A temporary log of every request that the suite's CLI runner, MCP sessions and status requests sent. Debug build: 675 before and 675 after, with equal arguments, exit statuses and work counts. Release build: the number of timed rounds varies by run, so the distinct requests of each test were compared. 486 were equal. One more came from `code_add_growth_per_doubling`, where 2 of 186 runs read 1 file instead of 3. The log of the corpora had delayed that run until the configuration was 2 s old. Without that log its 21 runs all read 3.
- A temporary hash of every generated corpus, by test: 98 in the debug build and 94 in the release build, all equal.
- `pnpm run checks:fast` passed, with the same 1,066 nextest cases by name and 248 npm tests. Both `wasm32` checks passed. `berth --exclusive pnpm nx run mara:test:performance` passed, 49 cases as before.
- `verification-changes` and `test-changes` returned only their `complete` row. No marker was lost or moved.

Broken on purpose, then restored:

- `Process::start` without the given environment: `grammar_get_counts`, `warm_get_of_code_reads_no_document` and two more failed.
- `Process::finish` with the first line of stderr: `cold_counts`.
- `scaling::corpora` empty: `cli_growth_per_doubling` and `mcp_growth_per_doubling`.
- `Session` without its first two `get`: both `warm_get_of_*` tests.
- `Runtime::run` without its directory: `daemon_counts` and `warm_daemon_growth_per_doubling`.
- `idle_period::mara` without the directory: `warm_daemon_growth_per_doubling` and `a_release_build_has_no_test_idle_period`.
- `cpu_time::read` with the thread's clock always: `warm_daemon_growth_per_doubling`.
- `Written::distinct` for every file: `hub_counts` and `a_rename_that_rewrites_markers_scans_only_the_code_it_wrote`.
- `addresses` past the end of the file: `grammar_get_counts` and `cold_get_of_code_reads_no_document`.
- `temporary` read-only: `code_add_counts` and four more.

No test covers the ratio in `scaling.rs`. Reading shows the same two medians.

Seen on the way: with `cpu_time::read` returning zero, `prime_growth_per_doubling` and `warm_daemon_growth_per_doubling` pass, because the children's time still counts. The code before this change has the same gap.

Reported bugs that sit in these files keep their behavior: `mara-tests-22/b4` to `b6`, `mara-tests-23/b1` and `b3`, `mara-tests-24/b1` to `b3`, `mara-tests-25/b1` and `b2`, `mara-tests-26/b2` and `b3`.
