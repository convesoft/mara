---
title: Share three small helpers between the suites of mara
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:12:25Z
closed_at: 2026-12-25T19:57:33Z
---

Goal: three small helpers that several suites of `mara` each wrote for themselves exist once, and the suites test exactly what they test today.

This is unit `X09` of the cross-area merges of the slop audit. ADR-TEST-SUPPORT-MODULES says where the shared code lives and how a suite includes it.

- [x] `mara-tests-27/f2`: `mcp` and `prime` check the full guide with `support/guide.rs`. The two copies were identical.
- [x] `mara-tests-32/f10`: `reads` and `validation` walk a project with `support/entries.rs`. The copies differed. The one of `validation` told a directory from an empty file, but not a file from a symbolic link to equal bytes. The one of `reads` told those two apart, but gave a directory, an empty file and a link the same bytes. The shared one records the type of each entry, so it tells apart whatever either copy did. The new test `the_tree_tells_a_directory_an_empty_file_and_a_link_to_one_apart` in `reads` fails on both old copies.
- [x] `mara-tests-35/f2`: `results` and `template` read a report fixture with `report_fixture` in `support/reporters.rs`. The copies differed only in the panic message. The one that names the path wins.
- [x] Each changed suite runs the same tests by name as before, and a broken check in each shared helper fails a named test.

Known bug left as it is: `reads/unchanged.rs` takes its first snapshot after a first read has already run (`mara-tests-32/b3` of the audit).

## Summary of Changes

- `support/guide.rs` holds the heading, the sections and the check `full_guide`. `support/entries.rs` holds `tree`. `support/reporters.rs` gained `report_fixture`. The copies are gone.
- Each suite includes its support file from the module that uses it. `mcp/main.rs`, `reads/main.rs` and `validation/main.rs` stay as they were. CI's `support_users` returns `mcp prime`, `reads validation` and `results template` for the three files.
- No CI script changed, although the audit asked for it. CI derives the suites since ADR-TEST-SUPPORT-MODULES.

Proof:

- `pnpm run checks:fast` exits 0. It runs 1,067 nextest cases, the 1,066 of before and the new one, and the same 248 Vitest cases. An earlier run failed only `mara::hosts library_timing`, at 221 ms of 200 ms while another checkout ran its tests. That suite passed when it ran alone.
- `mcp` (33), `prime` (8), `reads` (43), `validation` (31), `results` (27) and `template` (102) run the same tests by name as before, and `reads` also runs the new one.
- A wrong section in `support/guide.rs` failed `a_project_gets_the_full_guide_wherever_it_is_found` in `prime` and `in_a_project_the_full_guide_names_every_tool_it_needs_and_only_listed_ones` in `mcp`.
- The current time in place of the modification time in `support/entries.rs` failed `no_read_changes_a_file_of_a_broken_project` in `reads` and `no_validation_run_changes_the_project` in `validation`.
- A wrong directory in `report_fixture` failed `a_malformed_report_prints_no_rows` and others in `results`, and `a_real_apex_report_gives_each_contract_the_results_of_its_own_tests` in `template`.
- `verification-changes` and `test-changes` against `40f577da` report no loss. No marker was lost or moved.

Ruled out: either old walk unchanged as the shared one, because each misses a change that the other finds. The review of the pull request found this for the walk of `validation`.
