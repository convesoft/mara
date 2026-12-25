---
title: Reuse the request and daemon helpers in the performance suite
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:28:31Z
closed_at: 2026-12-25T19:49:56Z
---

## Goal

The performance suite of `mara` sends MCP requests and starts daemons with the helpers that the other suites already share. It measures exactly what it measures today.

## Context

Unit `X08` of the cleanup, on top of `mara-k7ww8k`. The shared code follows ADR-TEST-SUPPORT-MODULES. The tests keep their links to REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-TEST-IDLE-PERIOD, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.

## Tasks

- [x] `code_add.rs` splits the arguments of a case by the operations of the usage, not by a second table.
- [x] `code_add.rs` builds its MCP requests with `mcp_request` of `support/requests.rs`.
- [x] `idle_period.rs` and `code_get.rs` use `Runtime` of `performance/daemon.rs`.
- [x] `warm.rs` checks a settled input in one place.
- [x] `warm_scaling.rs` kills its daemon once.
- [x] The work counts of every performance test are the same before and after.

## Summary of Changes

The six duplicates are gone, 114 lines net. What each merged helper does on the wire and on disk:

- **Usage.** Before, `code_add.rs` ran `mara --debug-stats` in the corpus and parsed the usage. Now `usage()` runs `mara` in the temporary directory. Both start one process with `MARA_NO_DAEMON=1`. The old run reported 0 for every work count, so it read no project file. Both give the same 30 operations.
- **MCP requests.** `mcp_request` names positional arguments from the usage, the old copy from the schema's `required`. It sends nothing itself, and reads the file of `--input` once, as the copy did. A temporary assertion in the test found all 27 requests equal.
- **Runtime directory.** Same mode 0700, same `Daemons` guard, no process started. The guard still drops before the directory. The prefix of the idle test changes from `mara-idle-` to `mara-run-`.
- **Settled input.** Same assertions. The check that a derivation ran before a late request now comes first, and one failure message names its case.
- **Daemon of the scaling test.** The guard's own drop kills it, on every path. The removed `Drop` killed it a first time and waited another 500 ms, after the timed runs.

Proof:

- A temporary log of every request that the suite's CLI runner sent in a debug build: 632 before and 631 after, in 55 tests. Arguments, exit status and all eight work counts are equal. The missing one is the usage run above.
- `pnpm run checks:fast` passed. The same 1,066 nextest cases passed before and after, by name.
- `berth --exclusive pnpm nx run mara:test:performance` passed with the sources of the base and with the change, 49 cases each, the same names. Both `wasm32` checks passed.
- `verification-changes` and `test-changes` returned only their `complete` row. No marker was lost or moved.
- Broken on purpose, then restored. `mcp_request` without reading `@<file>` failed `no_other_operation_connects_to_another_machine`. `Runtime` with mode 0755 failed both `warm_get_of_*` tests. The settled-input check with 2 reads failed `an_input_read_before_it_settled_is_read_again_and_nothing_else` and `the_request_after_a_write_reads_the_written_file_again`.

Left as it is: `code_add.rs`, `warm.rs` and `warm_scaling.rs` still build a runtime directory of their own, because no finding of this unit names them.

Seen at the base: `an_added_removed_or_renamed_document_is_parsed_only_when_its_contents_are_new` failed once under load, with 2 parses instead of 1, and passed in every later run.
