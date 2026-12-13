---
title: A. Test parser and template behavior independently of the checkout
status: done
type: task
parent: mara-nr89es
created_at: 2026-12-13T16:52:55Z
closed_at: 2026-12-13T17:23:23Z
---

A documentation edit must leave the fixture tests independent. Keep repository validation in `mara:validate`.

- [x] Branch from the plan on trunk. Own `crates/docs-checks/`, the two stale docs-checks comments in `crates/mara/tests/init.rs`, `ADR-NX-RUST-TASKS` and `VER-PROJECT-INIT` on their current pages.
- [x] At Decide, preserve REQ-SOURCE-IS-PUBLISHED-FORM, REQ-SCHEMA-INSPECTION and REQ-PROJECT-INIT. Update the cache and proof claims. Keep the existing docs-checks target.
- [x] Replace directory walks, Markdown table reads and DES fence extraction with small owned fixtures. Cover anchor recognition outside fences, line endings, links, spans, invalid inputs, config and schema loading, rule consumers, code language settings and the public fact format. Exercise the shipped engineering and empty files directly. C extends the same template cases to lean.
- [x] Remove the repository docs and project globs from the test inputs. Keep templates and TMPDIR. Leave the validator's inputs intact.
- [x] **Unit** Run `pnpm nx run docs-checks:test --skip-nx-cache`. Record passing cases for line endings, fenced anchors, invalid configurations and distinct built-in schemas. A malformed fixture must fail the intended assertion.
- [x] **Live** In a disposable copy of the committed tree omitting root `docs/` and `.mara/`, install with the frozen lockfile and repeat the uncached target. Expect exit 0. Check `pnpm nx show project docs-checks --json` and the normal checkout's `pnpm nx run mara:validate` to confirm separate coverage.
- [x] **Perf** Compare the resolved inputs on trunk and head. Require zero root docs or project globs in docs-checks and zero missing template globs. Record the epic's CPU gate at or below 2.3×.

## Summary of Changes

- 34e39a0 replaces the checkout readers with owned Markdown and TOML fixtures and checks the shipped engineering and empty files. Updated ADR-NX-RUST-TASKS and VER-PROJECT-INIT. REQ-SOURCE-IS-PUBLISHED-FORM, REQ-SCHEMA-INSPECTION and REQ-PROJECT-INIT are unchanged.
- Unit passed. `pnpm nx run docs-checks:test --skip-nx-cache --output-style=static` ran 9 tests, all passed. Cases include `reads_unfenced_items_and_link_spans_with_lf_crlf_and_cr`, `reports_a_malformed_row_and_keeps_both_items`, `rejects_malformed_and_unsupported_configurations_and_schemas`, `engineering_lists_its_types_and_relations_and_exposes_their_details` and `empty_has_statuses_but_no_declarations_or_rules`.
- Live passed. Extracted `git archive 34e39a0 -- . ':!docs' ':!.mara'` in a disposable directory, ran `git init`, `pnpm install --frozen-lockfile` and the same uncached target. All 9 passed with neither directory present.
- In that copy, removing an accepted status value produced `malformed-row` at line 23. Separately, leaving `format_version =` on line 1 of the schema fixture failed only `loads_the_schema_and_code_language_from_a_project` with `toml-syntax` at the expected line. Both runs exited 1. Restored fixtures matched the commit and all 9 passed again.
- `pnpm nx show project docs-checks --json` on 9d74ad1 and 34e39a0 showed only two removed test inputs, the root docs and project globs. Zero remain. The template glob and TMPDIR remain. The resolved `mara:validate` target was identical. In the normal checkout `pnpm nx run mara:validate` and direct `project validate` both reported 0 errors and 0 warnings.
- Deslop and `git diff --check` passed. The parent owns independent review, integrated checks and the CPU gate.

## Integration

- Claude found two stale proof claims and incomplete checks of engineering declarations in de4ee76. Fixed both in 7883dda. DES-PROJECT-CONFIGURATION and DES-SCHEMA-MODEL no longer claim tests load their examples. The fixture checks all 25 schema responses, including fields, status lists and target constraints.
- In an isolated copy without root docs or .mara, changing NEED- to WANT- failed the need assertion. Restoring the shipped prefix passed all 9 uncached docs-checks tests. The root project validates with zero diagnostics.
- Both pnpm run checks:fast and berth --exclusive pnpm run checks passed on 7883dda. Baseline 9d74ad1 and head both passed the 32 selected release tests including project_init_counts and project_init_growth_per_doubling within the 2.3× bound. The resolved docs-checks test inputs still include templates and exclude the two checkout globs.

## Decisions made

- Pin the full public engineering declarations in a test-owned fixture derived once from fdcc2f1. Tests read no prose or root project files.
