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
- [x] `mara-tests-32/f10`: `reads` and `validation` walk a project with `support/entries.rs`. The copies differed. The one of `validation` wins, because it tells a directory from an empty file and reads every entry that is not a directory. The one of `reads` recorded no bytes for both a directory and an entry that is neither a file nor a directory.
- [x] `mara-tests-35/f2`: `results` and `template` read a report fixture with `report_fixture` in `support/reporters.rs`. The copies differed only in the panic message. The one that names the path wins.
- [x] Each changed suite runs the same tests by name as before, and a broken check in each shared helper fails a named test.

Known bug left as it is: `reads/unchanged.rs` takes its first snapshot after a first read has already run (`mara-tests-32/b3` of the audit).

## Summary of Changes

- `support/guide.rs` holds the heading, the sections and the check `full_guide`. `support/entries.rs` holds `tree`. `support/reporters.rs` gained `report_fixture`. The copies are gone.
- Each suite includes its support file from the module that uses it. `mcp/main.rs`, `reads/main.rs` and `validation/main.rs` stay as they were. CI's `support_users` returns `mcp prime`, `reads validation` and `results template` for the three files.
- No CI script changed, although the audit asked for it. CI derives the suites since ADR-TEST-SUPPORT-MODULES.

Proof:

- `pnpm run checks:fast` exits 0, with 1,066 nextest and 248 Vitest cases before and after. An earlier run failed only `mara::hosts library_timing`, at 221 ms of 200 ms while another checkout ran its tests. That suite passed when it ran alone.
- `mcp` (33), `prime` (8), `reads` (43), `validation` (31), `results` (27) and `template` (102) run the same tests by name as before.
- A wrong section in `support/guide.rs` failed `a_project_gets_the_full_guide_wherever_it_is_found` in `prime` and `in_a_project_the_full_guide_names_every_tool_it_needs_and_only_listed_ones` in `mcp`.
- The current time in place of the modification time in `support/entries.rs` failed `no_read_changes_a_file_of_a_broken_project` in `reads` and `no_validation_run_changes_the_project` in `validation`.
- A wrong directory in `report_fixture` failed `a_malformed_report_prints_no_rows` and others in `results`, and `a_real_apex_report_gives_each_contract_the_results_of_its_own_tests` in `template`.
- `verification-changes` and `test-changes` against `40f577da` return only their `complete` row. No marker was lost or moved.

Ruled out: the walk of `reads` as the shared one, because it cannot tell a directory from an empty file.
