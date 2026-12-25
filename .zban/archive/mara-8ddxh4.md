---
title: Make the daemon suite's weak tests fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:38:31Z
closed_at: 2026-12-25T21:01:57Z
---

## Goal

Each of the 18 weak tests that the audit found in the `daemon` suite of `mara` fails when the behavior it names breaks.

Mara items whose tests change: REQ-BROWSER-ACCESS-AUTHORIZED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-NEVER-STALE, REQ-FIRST-CALL-IN-PROCESS, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-INTERRUPTED-EDIT-LOSES-NOTHING, ADR-ON-DEMAND-DAEMON. No item changes.

## Context

Audit unit `strengthen:mara-tests/daemon`: 18 findings in eight files of `crates/mara/tests/daemon`. Only tests change. No timeout, deadline, retry count or poll interval changes, and no new check depends on timing.

- [x] Each finding is confirmed in the code, and its test asserts the missed behavior
- [x] For each finding but `mara-tests-15/f3`, which removes a check that could not fail, a change to the product passes the old test and fails the new one
- [x] Each strengthened test passes ten times in a row, at least three of them beside another build or test run
- [x] The suite runs the same tests by name as before

## Summary of Changes

All 18 findings are applied, in nine files of `crates/mara/tests/daemon`. No product code, test name, `@mara` marker, timeout, deadline, retry count or poll interval changes.

Proof, on Linux against the base `764ce4ff`: `pnpm run checks:fast` passed, with the same 781 nextest cases of `mara` as the base, 90 of them in this suite. `verification-changes` and `test-changes` returned only their `complete` row.

One product change was made at a time. The old test passed under each, and the new one failed at the new assertion:

| Finding | Product change | Failed test |
| --- | --- | --- |
| `12/f1` | `status` omits a null `port` and `token` | `browser::daemons_started_without_the_listener_never_listen` |
| `12/f1` | the preflight allows `X-Authorization, X-Content-Type` | `browser::every_unauthorized_request_is_refused_alike` |
| `12/f2` | an allowed preflight raises `served`, or writes a file in A | the same |
| `12/f3` | the counter `file_reads` is renamed | `browser::operations_a_browser_cannot_run_are_unavailable` |
| `12/f4` | a listening daemon drops a session at once | `browser::the_listener_outlives_the_idle_period_and_ends_with_stop` |
| `12/f5` | `malformed-request` stands only in a nested field | `browser::a_body_shorter_than_its_length_is_malformed` |
| `14/f2` | the daemon keeps the first contents of an input file | `fresh::an_edited_program_input_or_code_file_is_seen_by_the_next_request` |
| `14/f2` | the daemon refuses validations | `fresh::a_validation_answers_for_the_files_it_read_and_the_next_for_the_files_after` |
| `14/f2` | the daemon refuses the second read of B | `fresh::idle_sessions_are_dropped_and_the_daemon_exits_with_the_last` |
| `14/f4` | a call served in-process starts no daemon | the same |
| `14/f7` | the daemon refuses `get` | `grammar::a_grammar_load_holds_up_only_requests_for_its_grammar` |
| `15/f1` | `started`, `pid`, `unavailable` or `sessions` is omitted when false, null or empty | `status_start_and_stop_with_and_without_a_daemon`, `status_during_startup_reports_no_daemon_or_the_one_starting`, `ten_starts_at_once_leave_one_daemon`, `browser::malformed_operation_arguments_run_nothing` |
| `15/f2` | the stats line omits the counters when all are 0 | `deadlines::a_client_of_a_daemon_that_stopped_answering_gives_up_and_runs_nothing` |
| `15/f4` | the daemon sends two stray bytes after its answer to `stop` | `the_daemon_answers_stop_before_it_exits` |
| `15/f12` | `mara mcp` runs every call in-process beside the daemon | `mcp::a_server_serves_in_process_until_a_daemon_runs_and_then_through_it` |
| `15/f13` | `initialize` returns an error, or a call's response has version 1.0, a stale ID or a third result field | `mcp::a_server_sends_calls_to_the_daemon_that_the_cli_started` |
| `16/f4` | `project fix` omits `repairs` | `parity::the_daemon_answers_each_document_operation_as_direct_mode` |
| `17/f3` | the watcher ignores events of changed contents | `watches::watches_follow_a_directory_moved_away_and_copied_back_or_created_again` |
| `17/f8` | a move writes another MID, or validation reports no `duplicate-mid` | `writes::a_move_whose_daemon_is_killed_at_its_second_file_is_left_interrupted_and_reported` |
| `17/f9` | the daemon refuses the create, update, repeated update or read | the four tests of `writes.rs` that the finding names |

`15/f3` removes a comparison that no product change could fail, because `succeeded` already requires exit status 0.

The strengthened tests passed ten times in a row, four of those beside the `relink` and `validation` suites.

Idle periods without a dependence on speed: the listener test requires that a session is gone only once 4 s have passed since before its read was sent, which holds on a machine of any speed. The check that B's session opened again accepts its absence only when 4 s have passed since A was last used.

Ruled out:

- Asserting that a session is open right after a read. On a slow machine its 4 s may have passed.
- Checking response IDs in `Server::receive`. `Session` in `reads.rs` has several requests in flight.
- Keeping `nothing` and `no_work` in `main.rs`, which would pass 1,000 lines. They are in `client.rs`, with the suite's other shared helpers.

In a release build, the idle part of the listener test is skipped, because such a build ignores `MARA_TEST_IDLE_SECONDS`. Before, the test always timed out there. No release build was run.
