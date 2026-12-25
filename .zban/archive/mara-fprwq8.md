---
title: Share the rule projects of the facts, hosts and programs suites
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:12:00Z
closed_at: 2026-12-25T19:22:25Z
---

## Goal

The `facts`, `hosts` and `programs` suites of `mara` take their rule projects from one place and test exactly what they test today.

## Context

Unit `X05` of the slop audit. The host fixtures repeat the documents, schemas and configurations of the `facts` and `programs` suites. All three suites repeat the MID and item formatters. `programs.test.ts` repeats the fact program of `facts/rows.rs`. The shared files follow ADR-TEST-SUPPORT-MODULES.

Findings: `clones-01/f2`, `clones-01/f3`, `clones-02/f5`, `clones-03/f5`, `mara-tests-19/f2`, `mara-tests-19/f3` and `mara-tests-19/f4`.

## Tasks

- [x] Compare every copy, then move the shared code to `support/rule_projects.rs` and `support/facts.dl`
- [x] Select the host tests for a change of `support/facts.dl` in the coverage rule
- [x] Show that each new file is live and which suites CI selects for it
- [x] Show that the three suites run the same tests by name as before

## Summary of Changes

All seven findings are applied. `support/rule_projects.rs` holds the MID and item formatters and the files of both projects. `support/facts.dl` holds the fact program, which Rust embeds and the browser test reads. 138 lines go, not counting this issue.

- **Copies.** A scratch program ran the old builders of the three suites beside the shared ones: every file was byte-identical. The two copies of the fact program were identical too. One difference stays: only the hosts write the configuration of the fact project up front, so `facts::files` leaves it out and the hosts write `facts::CONFIG`. The body of an item is now an argument.
- **Local test selection.** cargo-affected sees neither a file that the browser test reads nor one that `include_str!` embeds. The rule of the host tests now names `support/facts.dl`, and a new rule selects `mara::facts` for it. `scripts/check-coverage-selection.sh` needs no change, because it edits only the engine and no test was added or renamed.
- **CI selection.** `integration-scope.sh`, run on a copy of the tree with a change to one file, selects `facts hosts` for `facts.dl` and `facts hosts programs` for `rule_projects.rs`. Neither takes the fallback.

## Proof

- `pnpm run checks:fast` passes. It runs the same 1,066 Rust tests by name as the base `40f577da`.
- `pnpm nx run mara:test --test <suite>` runs the same tests by name as the base: 5 in `facts`, 10 in `hosts` and 77 in `programs`.
- `verification-changes` and `test-changes` give only their `complete` row. No marker was lost or moved.
- A changed `r_title` rule in `facts.dl` fails `rows::item_title_revision_field_and_edge_rows_are_what_get_and_relation_list_give`. An ill-typed one fails `browser_programs`.
- A changed owner in `rule_projects.rs` fails `explain::an_invariant_row_is_explained_down_to_its_item_and_relation_rows`. Both files were restored.

## Ruled out

- A crate for test support, which ADR-TEST-SUPPORT-MODULES rejects.
- Writing the configuration in `facts::files`: the `facts` suite would get a file that its project does not have today.
