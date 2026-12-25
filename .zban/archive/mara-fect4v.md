---
title: Hold each repeated helper of the mcp, results, template and validation tests once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:57:20Z
closed_at: 2026-12-25T21:58:36Z
---

Outcome: the suites `mcp`, `results`, `template` and `validation` of `mara` hold each repeated helper and test body once, and every test still fails in each case in which it failed before.

Second half of the slop audit's row `merge-small-mara-tests-areas`. Findings: mara-tests-20/f3, mara-tests-20/f4, mara-tests-21/f3, mara-tests-21/f4, mara-tests-21/f5, mara-tests-21/f7, mara-tests-22/f4, mara-tests-22/f7, mara-tests-36/f1, mara-tests-36/f2, mara-tests-40/f4, mara-tests-40/f5, mara-tests-42/f4, mara-tests-42/f7, mara-tests-43/f2, mara-tests-43/f3, mara-tests-43/f4, mara-tests-43/f5, clones-05/f4, mara-tests-44/f1, mara-tests-45/f2.

Mara item: ADR-TEST-SUPPORT-MODULES (unchanged).

- [x] Each caller of a removed copy uses the shared helper
- [x] The log of every `mara` child is equal before and after, except for the run removed on purpose
- [x] Each shared helper, when broken, fails a named test in each suite that uses it

## Summary of Changes

All 21 findings are merged. No test, `@mara` marker or Mara item changes.

- `mcp`: `mara(directory)` prepares every child, from `support/command.rs`, which this suite did not include before, plus `TMPDIR`. `cli`, `Server::spawn` and the concurrent writer use it. `Server::initialize` holds the handshake of `Server::start` and `Seen::of`, `create_goal` the arguments of a new goal, and `update_guide` and `Parity::refused` replace their copies.
- `results`: `write_for(dir, name, root)` replaces `describe`, `write_vitest` and `write_go_list`, which differed only in the name of the fixture.
- `template`: `with_unreadable_code` holds the project with an unreadable file, and `supply` the arguments of four gate and report calls. `a_report_shows_whether_all_code_was_read` prints the proof that failed instead of running the report again.
- `validation`: `seed` calls `seed_at`. `uses_only` takes the root of the selected project instead of repeating how Mara finds it.

What differs from before:

- `Seen::of` now also requires protocol version 2025-11-25 in the answer, as `Server::start` did.
- `an_implemented_requirement_with_passing_results_passes` no longer repeats the `verified` gate on the same input as `verification_passes_require_complete_verification_results`, which still checks it. It keeps the `release-ready` gate.
- `a_result_for_another_candidate_or_revision_does_not_count` loses `assert_ne!(outcome, "passed")`, because the next line requires `failed` or `unavailable`.

Proof against the base `0c72cf8a`:

- A temporary log in `main` recorded the arguments, environment, directory and exit status of each `mara` child, by test, and the `mcp` suite also logged each output it got back. After replacing random directory names, MIDs, the hashes and cursors that depend on them, the logs of these four suites are equal except for the one `verified` gate named above.
- Each shared helper was broken once and the file restored. Failing tests per break: `mcp` directory of `mara` 29, `MARA_NO_DAEMON` in `support/command.rs` 2, `Server::initialize` 32, `create_goal` 9, `update_guide` 6, `Parity::refused` 16; `results` `write_for` 7; `template` `with_unreadable_code` 2, `supply` 18; `validation` `seed_at` 1, `uses_only` 2.
- `pnpm run checks:fast` passes with 781 tests in `mara`, the same by name as the base. `verification-changes` and `test-changes` return only their `complete` row, with 1,276 tests in source before and after. No marker is lost or moved.

Ruled out: one `TMPDIR` in `support/command.rs`, because the other suites that include it run without that variable.

Reported audit bugs in the edited code keep their behavior: `write_for` in `results/runners.rs` puts the directory into JSON without escaping it, as its three copies did, `template/code.rs` accepts any missing source in the proof of the unreadable file, and `mcp/writers.rs` counts any reported error as a refusal.
