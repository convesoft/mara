---
title: Reuse the corpus helpers in the performance suite
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:28:24Z
closed_at: 2026-12-25T19:43:47Z
---

## Goal

The performance suite of `mara` builds its test corpora with the helpers the other suites already share, and it measures exactly what it measures today.

## Context

Unit `X07` of the slop audit. `performance/scaling.rs` repeats the configuration, the random generator and the file writer of `support/corpus.rs`. The host fixtures repeat the writer too. The corpus generator repeats the MID encoder and the relative paths of `mara_engine::write`. Two performance tests build the same moved hubs. The shared file follows ADR-TEST-SUPPORT-MODULES. The tests verify REQ-NEAR-LINEAR-SCALING and REQ-WORK-FOLLOWS-CHANGE.

Every generated corpus must stay byte-identical, or timings and work counts stop being comparable with earlier runs.

Findings: `mara-tests-19/f5`, `mara-tests-24/f4`, `mara-tests-24/f5`, `mara-tests-24/f6`, `mara-tests-24/f7`, `mara-tests-26/f12`, `mara-tests-37/f4` and `mara-tests-37/f7`.

## Tasks

- [x] Compare every copy, then replace it with the shared helper
- [x] Show that every corpus has the same hash as before, at each size
- [x] Show that the performance tests report the same work counts as before
- [x] Show that the shared helper is live and that the same number of tests runs

## Summary of Changes

All eight findings are applied. 56 lines go, not counting this issue.

- **`support/corpus.rs`** makes `CONFIG`, `write` and the random generator public. It takes MIDs and relative paths from `mara_engine::write`.
- **`performance/scaling.rs`** uses that configuration, generator and writer in place of its copies.
- **`performance/work_counters.rs`** holds `moved_hubs`, which the count test and the scaling test each call.
- **`hosts/fixtures.rs`** uses the shared writer.

The copies differed in one way: the shared writer names the path when it fails, and the copies did not. The shared one won. It writes the same bytes.

## Proof

- A temporary test wrote 95 project trees before the first edit and after the last: every corpus, hub, stress, vocabulary and documented project at sizes 1, 4 and 16, and the corpora and hubs also at 64. The SHA-256 of every tree is equal.
- `berth --exclusive pnpm nx run mara:test:performance` passes on the release build.
- The JUnit report holds no work counts, so a temporary log took the 676 stats lines that the debug run of the suite reads, before and after. 674 were equal. Two lines of `code_add::no_other_operation_connects_to_another_machine`, which checks no counts, had fewer file reads in the run of the base. Run alone, that test gave the same counts in six runs of the base and six of the change. The work counts of the release run were not logged.
- `pnpm run checks:fast` passes with the same 1,066 Rust tests by name and 248 npm tests as the base `5d494869`. `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.
- `verification-changes` and `test-changes` give only their `complete` row. No marker was lost or moved.
- A wrong link path in `render_item` fails `work_counters::cold_counts`. A changed line of the hub's trailing page fails `work_counters::moved_hub_fix_counts`. So does `moved_hubs` without the move. Each file was restored.

## Ruled out

- Moving `moved_hubs` to `support/corpus.rs`: only the performance suite uses it.
