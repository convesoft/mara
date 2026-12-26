---
title: Hold each repeated piece of the daemon suite's test code once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:07:38Z
closed_at: 2026-12-25T20:17:25Z
---

## Goal

The `daemon` suite of `mara` holds each repeated piece of test code once, and tests exactly what it tested before.

Mara items: ADR-TEST-SUPPORT-MODULES. No item changes.

## Context

Audit unit `merge:mara-tests/daemon`: 26 findings, and three that the cross-area design handed to it (`mara-tests-13/f11`, `15/f7`, `17/f5`). The shared code stays in `crates/mara/tests/daemon`.

- [x] Each merged duplicate has one copy, and every caller uses it
- [x] The suite runs the same tests by name as before
- [x] A broken check in each shared helper fails a named test

## Summary of Changes

27 of the 29 findings are applied, in the twelve files of `crates/mara/tests/daemon`. No test, assertion, Mara item or `@mara` marker is lost, and no timeout, deadline, retry count or poll interval changes.

Where the copies went:

- `main.rs`: `Test::served`, `Test::with_long_base`, `Test::two_builds` and `create`, which gives the arguments of `item create`. The runtime directory test uses its own `mode_base` and `mode_mara` for all modes. `build_key` uses `Build::of_file`.
- `caller.rs`: `running_evaluation` is the only scan of `/proc` for Soufflé. It takes a predicate on the process ID.
- `mcp.rs`: `Server::with_args` holds the start and handshake of `mara mcp`. `Session` in `reads.rs` wraps it and still matches responses by ID.
- `reads.rs`: `wait_for_pause`. `browser.rs`: `wait_until` and the loop over allowed origins and projects. `grammar.rs`: `code_project`.

How the copies differed:

- `Session` waited for the response with the ID of `initialize`, and `Server` took any message. The shared handshake requires that ID in the first message. IDs now start at 0 in both, as `Session` had it.
- `Session` still starts `mara mcp` without `--debug-stats`.
- `reads.rs` still accepts only a Soufflé that descends from the daemon. `fresh.rs` still accepts any in the test's directory, although `mara-tests-14/f3` proposed the stricter check.
- `watches.rs` counted the lines of the derivation reports. `Reports::seen` also parses them.
- Some failure messages now have the wording of the other copy.

Skipped: `mara-tests-13/f15` and `mara-tests-17/f7`. Their loops, which release a paused writer, have no deadline, and the shared one has 30 s. Merging them would add a deadline to two tests. The missing deadline of `deadlines.rs` is also a reported audit bug, so its fix is separate work.

Audit bugs left as they are in the edited files: the startup test in `mcp.rs` can pass when no daemon serves the follow-up read, the concurrent validation in `fresh.rs` can pass without the daemon, and the release in `deadlines.rs` can wait forever.

Proof, on Linux against the base `679f1268`:

- `pnpm run checks:fast` passed. The 779 nextest cases of `mara` are the same by name and result as at the base.
- The `daemon` suite, run by name, ran its 90 tests, and all passed.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,266 tests on both sides.
- One check was broken at a time, and the file restored. These tests failed, among others:

| Broken helper | Failed test |
| --- | --- |
| `running_evaluation` | `fresh::a_validation_answers_for_the_files_it_read_and_the_next_for_the_files_after` |
| `souffle_of` | `reads::reads_from_the_cli_are_answered_while_a_validation_runs` |
| `Test::served` | `grammar::the_daemon_loads_a_grammar_again_only_when_its_files_change` |
| `Test::two_builds` | `each_build_has_its_own_daemon` |
| `Test::with_long_base` | `client::without_a_runtime_directory_a_read_runs_in_process_and_creates_nothing` |
| `create` | `writes::ten_creates_sent_at_once_all_land` |
| `code_project` | `client::code_operations_through_the_daemon_match_direct_mode` |
| `wait_for_pause` | `warm::no_derivation_runs_between_a_writes_first_rename_and_its_hand_over` |
| `wait_until`, `Reports::seen` | `watches::a_sync_paused_at_its_system_calls_keeps_the_watcher_working` |
| `serves_allowed_reads` | `browser::the_listener_serves_the_allowed_origins_on_the_allowed_projects` |
| `Server::with_args`, `Session::record` | `reads::reads_from_one_mcp_session_are_answered_while_its_validation_runs` |
| `mode_base`, `mode_mara` | `a_runtime_directory_that_others_could_reach_is_refused` |
| `build_key` | `the_daemon_answers_stop_before_it_exits` |
| `stats` | `mcp::a_server_sends_calls_to_the_daemon_that_the_cli_started` |

Ruled out: all shared helpers in `main.rs`, as some findings proposed. The file would pass 1,000 lines, and the modules of this suite already import helpers from each other.

## Changes after the first review

The review of `b2887fc9` found three cases in which a merged test was weaker. All three are fixed, and 26 of the 29 findings remain applied.

- `mara-tests-15/f7` is now skipped too. `build_key` builds its key apart from `Build::of_file` again, so that the socket tests still notice wrong metadata in the daemon's own key.
- `wait_for_pause` takes the deadline of its caller. `reads.rs` uses that deadline again later.
- `client.rs` holds `two_builds` and `assert_daemons`, which compares sorted lists as both copies did. With its check inverted, `each_build_has_its_own_daemon` and `client::each_copy_of_the_binary_starts_its_own_daemon` failed.

This replaces what the summary above says of `build_key` and `Test::two_builds`.

## Changes after the second review

The review of `75559c2b` found one more weaker case. With request IDs from 0 in both MCP clients, a server that numbers its responses from 0 instead of returning the ID of the request would pass. `Server::with_args` now takes the first ID, so `Server` starts at 1 and `Session` at 0, as before. This replaces what the first summary says of the IDs.
