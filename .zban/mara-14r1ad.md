---
title: C. Make lean the default project template
status: in-progress
type: feature
parent: mara-nr89es
blocked_by:
  - mara-200npj
  - mara-m2dwe3
created_at: 2026-12-13T16:52:55Z
---

An omitted template and `--template lean` must produce identical usable projects. Keep explicit engineering and empty behavior.

- [x] Wait for A and B. Own `crates/mara/templates/lean/`, CLI init and guide sources, affected init, prime, host, MCP, rules and performance tests, `crates/docs-checks/tests/template.rs`, README and the affected project, agent, template, index and verification items. Leave the root project on engineering for this unit.
- [x] At Decide, revise REQ-PROJECT-INIT in place and lock REQ-AGENT-GUIDE, REQ-CLI-MCP-PARITY, REQ-REFUSED-EDIT-CHANGES-NOTHING, ADR-STATIC-AGENT-GUIDE and ADR-INIT-NOTE-WITHOUT-PROJECT. Specify lean enforcement and grounding as observable requirements. Keep DES-PROJECT-INIT and VER-PROJECT-INIT accurate until D.
- [x] Embed only `schema.toml`, `config.toml`, `rules/invariants.dl` and `rules/grounding.dl` from `/home/araketski/Work/github.com/araketski/increment/mara-template/` at `11260737b5c1cb282dea23c8d013ebce118180a4`. Compare bytes at import. Tests must run without that checkout. Preserve config-last writes, existing-file and symlink refusals, cleanup, created-file order and invalid-option diagnostics.
- [ ] Update CLI and MCP onboarding, including the static guide's Need example. Exercise a hand edit the new default accepts. Retain schema-independent guidance and the existing engineering gate tests. Review the changed interaction with the operator.
- [x] **Unit** Run `pnpm nx run docs-checks:test` and `pnpm nx run mara:test`. Test all three shipped schemas directly. With code indexing enabled, prove that implements alone fails, verifies satisfies behavioral checks, structural requires enforces, and pure decisions need no proof. Only an accepted verification-gap threatening the exact subject with a distinct accepting ADR can waive it. Reject self-acceptance, operational, draft and unrelated waivers.
- [x] **Live** Run `project init` in four empty roots with omitted, lean, engineering and empty options. Compare created lists and bytes for the first two. Run `schema validate` and `project validate` on all four. Confirm CLI and MCP parity, an untouched tree after refused re-init and exit 2 for an unknown template. Exercise `query view grounding --id REQ-EXAMPLE`, `query view file-grounding --input path=src/` and `query view enforcement-map` on a marked lean fixture. Record expected IDs and a failing validation after removing its sole check.
- [ ] **Perf** Extend `project_init_counts` to omitted and all named templates. Require zero counted work. Compare `project_init_growth_per_doubling` with trunk via the epic's release probe. Fail above 2.3×.

## Decisions made

- Reuse the shared CLI and MCP template selector and the config-last writer. No runtime source checkout or new test framework is needed.
- Use `Derives from` between draft requirements in the static guide. Lean and engineering both accept it. Keep the lean contracts on the indexed project page and the root project on engineering.
- Compare successful init JSON and bytes exactly. For malformed options, check the code, zero work and unchanged files separately because the CLI names `--template` and MCP names `template`.

## Verification

- Base `ecfe932`, claim `bfea971`, implementation `9bafc69`. Updated REQ-PROJECT-INIT, DES-PROJECT-INIT, DES-AGENT-GUIDE, VER-PROJECT-INIT and VER-AGENT-GUIDE. Added REQ-LEAN-ENFORCEMENT, REQ-LEAN-GROUNDING and VER-LEAN-RULES.
- `cmp` matched all four shipped files against both the pinned Git blobs and the source files. `pnpm install --frozen-lockfile` succeeded.
- `pnpm nx run docs-checks:test` passed 11 tests. `lean_declares_four_types_and_their_enforcement_links` and `lean_programs_declare_the_relations_their_consumers_read` read the shipped files directly.
- `pnpm nx run mara:test` passed 634 tests with 14 skipped. `writes_each_template_in_order_into_the_working_or_a_named_directory`, `refuses_to_overwrite_and_changes_nothing` and `refuses_a_file_created_while_it_waits_and_leaves_nothing_behind` cover ordered writes, collisions and cleanup. `an_item_written_by_hand_after_a_title_and_introduction_is_listed_after_one_fix` validated the guide in both schemas.
- `init_defaults_to_lean_and_refuses_existing_projects` compared CLI and stdio MCP. `undeclared_or_malformed_arguments_are_rejected_before_anything_runs` checked invalid templates on both. The first run exposed a mistaken test assumption about host-specific argument text. The focused rerun passed all 71 init, prime, MCP and template tests.
- `behavioral_checks_allow_verifies_but_structural_checks_require_enforces`, `only_an_accepted_gap_and_a_distinct_accepting_decision_waive_the_exact_subject` and `grounding_follows_code_links_but_implements_alone_is_no_check` passed. A waiver for REQ-R left REQ-OTHER unenforced. ADR-D could not accept its own gap.
- `project_init_counts` found zero counted work at 1×, 4× and 16× with no template and with each named template.

## Live checks

- Used `cargo run --quiet --bin mara -- --no-daemon` in disposable roots. `project init` and `project init --template lean` produced identical JSON and bytes. Explicit engineering matched the pre-change default. Those three roots and explicit empty passed `schema validate` and `project validate` with zero errors and warnings.
- Stdio `project_init` with no arguments matched CLI JSON and bytes. Re-init returned `existing-file` with no file changes. An unknown template exited 2 with `invalid-argument` and created no target.
- `query view grounding --id REQ-EXAMPLE` and `query view file-grounding --input path=src/` returned REQ-EXAMPLE, GOAL-LOGIN, ADR-LOGIN and RISK-LOGIN. `query view enforcement-map` showed ADR-LOGIN as `n/a` and REQ-EXAMPLE as `behavioral`. Removing its sole `verifies` marker left one `implements`, changed the state to `unenforced` and made validation exit 1 with `requirement-enforced`.
- The root `project fix` had nothing to fix. Root schema and project validation reported zero errors and warnings. The deslop pass and `git diff --cached --check` found no remaining cleanup.

The parent owns independent and operator review, aggregate checks, the release CPU comparison, the npm install scenario and closure.
