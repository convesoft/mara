---
title: Hold each repeated helper and block of the code suite once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:49:01Z
closed_at: 2026-12-25T22:05:03Z
---

Outcome: the `code` suite of `crates/mara/tests` holds each repeated helper and each repeated block once, and every test still fails in each case in which it failed before.

Unit `merge:mara-tests/code` of the slop audit. Findings: mara-tests-03/f3, mara-tests-04/f2, mara-tests-05/f1, mara-tests-06/f3, mara-tests-06/f4, mara-tests-06/f5, mara-tests-06/f6, mara-tests-06/f7, mara-tests-06/f8, mara-tests-07/f3, mara-tests-07/f4, mara-tests-07/f5, mara-tests-08/f4, clones-04/f6.

Test code only. No Mara item changes and no `@mara` marker moves.

- [x] Log what each child process is given and returns before the first edit
- [x] Merge the findings that the code still confirms
- [x] The log after the last edit equals the first
- [x] A break of each shared helper fails a named test, or the gap is recorded

## Summary of Changes

All 14 findings are merged, inside the six files of the unit. No file of `tests/support` changes.

How the copies differed:

- `grammar::stays_dropped` holds the three timed calls of the two dropped-grammar tests. Its least wait and the reasons in the message are parameters. The load test also required two connections in each answer. The parse test passes that check too, so it now makes it. The threads are compared before the parse test's deletion and no longer after it. They are the same recorded samples. The panic for a wrong number of connections now names the call.
- `edits::renames_only_markers` takes the files as they were before the first read, so a read that changes one still fails the grammar test. That test names `src/raw.rs` as one more file to keep. `edits::mcp_renames_alike` compares with `mara mcp` after the last link read, as both copies did, so a link read that changes a code file still fails both tests.
- `needs_file_permissions` in `main.rs` serves both tests of `facts.rs` and the one of `edits.rs`. The panic message of `edits.rs` now says "this case" and no longer names the rename-fails case. The message of `facts.rs` is unchanged.
- `diagnostics` in `main.rs` keeps the panic of `Project::problems` that shows the result. `item_validate` had a plain unwrap.
- `grammar::unavailable` also requires a text message, which the copy in `facts.rs` did not read. So `facts::fallback_links_are_visible_only_to_readers` is stricter too. A diagnostic with a missing path or line still fails that test, but the panic no longer shows the whole result.

The two findings that remove infrastructure:

- mara-tests-08/f4: `Mcp::start` accepted a missing `HOME`, but its only caller always passed one. It now takes the command of `Project::mara`, which requires a `HOME`. Without it, 11 tests fail, such as `grammar::names_the_declaration_that_holds_a_line`.
- mara-tests-06/f5: a test passed the `TMPDIR` that every `mara mcp` of the suite already gets, so the server cannot lack it. No test fails if the server does lack it. The log of the server's environment shows that it is still set.

Proof, on Linux arm64 against the base `0c72cf8a`:

- A temporary log recorded the arguments, directory and variables of each command that `Project::mara` builds, the output of the runs in `run`, `problems`, `add` and `item_validate`, and for each of the 46 `mara mcp` servers its command line, directory and whole environment from `/proc`, each message and its exit status. After replacing ports, random names and the hash of one cursor, the logs of 95 tests hold the same 700 commands and 258 messages before and after. The order is the same in all but one test. `languages::each_language_of_the_catalog_is_added_owns_markers_and_falls_back` runs threads, and its order differs between two runs of the base.
- Each shared helper was broken in turn, in the modules `add`, `declarations`, `edits`, `facts` and `grammar`:
  - `add` expects another status: 2 tests of `add` fail
  - `with_tests` installs no test query: 7 of `declarations`, 3 of them for Bats
  - `renames_only_markers` expects another ID, or `mcp_renames_alike` another result: both rename tests
  - a code file changes after the last link read: both rename tests
  - `src/raw.rs` is written again after the rename: the rename test with grammars
  - `grammar_row` gives another line: 3 of `facts`, `each_code_link_is_a_row_with_what_relation_list_gives` among them
  - `unavailable` finds nothing: 16, `facts::fallback_links_are_visible_only_to_readers` among them
  - `stalling` names an absent text: 4 of `facts` and `grammar`
  - `with_grammars` returns another line: the missing and the damaged grammar test
  - `stays_dropped` expects three connections, a longer wait or two threads: both dropped-grammar tests each time
  - `needs_file_permissions` refuses the current user: its 3 callers
  - `diagnostics` gives another line: 4, `facts::item_validate_reports_the_problems_of_the_code_it_read` among them
- `pnpm run checks:fast` passes. `mara` runs the same 781 tests by name as the base.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,276 tests in source before and after. No marker is lost or moved.

The first review found that one helper for the rename and `mara mcp` moved the comparison before the last link reads, which lost a case. The helper is now two.

Ruled out: a callback for the checks of `stays_dropped`, because a list of reasons covers both tests. A support file for the user check, because the other suites that repeat it are outside this unit.

The reported audit bugs in the edited files keep their behavior, such as the two gates that `grammar_threads` and the timeout tests lack.
