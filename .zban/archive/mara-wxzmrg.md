---
title: D. Migrate Mara's own documents, Rust evidence and agent workflow together
status: done
type: task
parent: mara-nr89es
blocked_by:
  - mara-14r1ad
created_at: 2026-12-13T16:52:55Z
closed_at: 2026-12-13T18:26:29Z
---

Keep one valid project at the landing commit. The old schema cannot express code verifies or enforces. Lean cannot read the old types and relations.

- [x] Wait for C. Own `.mara/`, `docs/**/*.mara.md`, the affected Rust comments and proof cases under `crates/`, AGENTS.md, README and links to removed pages. Do not recast engineering test data or change the shipped engineering template.
- [x] At Decide, retain REQ-STABLE-IDENTITY, REQ-SOURCE-IS-PUBLISHED-FORM, REQ-CODE-MARKER-LINKS, REQ-VALIDITY-COVERS-WHOLE-PROJECT, ADR-BUNDLED-DOCS and ADR-NX-RUST-TASKS. Page through `--format json item list --limit 100`. Map every old ID to a surviving ID and MID, guidance, executable proof or an explicit removal reason. Include items added by C.
- [x] Work by subject with the worktree CLI. Use mara-docs-layout, technical-writing and unslop. Keep concise user instructions, public formats, failure behavior, migration, packaging, enforcement and engineering opt-in reference. Preserve durable goals, observable requirements, non-obvious decisions and active risks. Preserve genuine drafts. Resolve inbound links before deletion. Use `item move` for surviving moves in a separate move-only commit with index and link repairs.
- [x] Remove DES, EVD, NEED, TERM, SCN, VER and VAL as item types, redundant prose, all seven verification pages and the inline VER-TEMPLATE-CASES. Preserve the behavior that their tests protect. Repair relative links, index entries and stale references to removed contracts.
- [x] Replace the root schema and rules with C's lean files. Remove knowledge, readiness and risk-matrix programs from the root only. Preserve `docs/**/*.mara.md`, `crates/**/*.rs`, both Rust prefixes, grammar 0.24.2 and the full blake3 checksum from the base. Replace old bases and strict links with valid lean relations.
- [x] Mark boundary implementations and actual structural or behavioral checks on surviving REQ or ADR IDs. Check grammar-derived relations, including tests. Do not count strings as markers. Add a missing check where possible. Bring genuine gaps and their separate accepting decisions to operator review. Never lower acceptance or invent a waiver to clear validation.
- [x] Replace engineering-only instructions and broken pointers in AGENTS.md. Keep the worktree binary, direct mode, Nx environment, frozen install, both check commands, Berth, safety, tracking and integration rules. Preserve the managed Nx block byte for byte. Keep at most 120 other lines and at most 60 README lines.
- [x] **Unit** Run `pnpm nx run docs-checks:test`, `pnpm nx run mara:test` and `pnpm nx run mara:validate`. Require the C enforcement cases and retained engineering cases to pass. Compare the ID map against paged results. Require zero missing survivor MIDs, removed item types or broken navigation links.
- [x] **Live** With the worktree binary run `project fix`, `schema validate`, `project validate` and a second fix with no new diff. Require zero errors. Inspect all pages of `query view enforcement-map` for accepted obligations. Require zero unexplained gaps or unavailable checks. Verify `query view file-grounding --input path=crates/mara/src/cli/init.rs` and `query view grounding --id REQ-PROJECT-INIT` return the expected intent. Follow README and index links in the committed package docs. Record the review of retained contracts and gaps.
- [x] **Perf** Compare the existing validation work counters and CPU scaling with trunk on the fixed corpus. Require zero counter regressions and growth at or below 2.3×. A smaller docs tree alone proves no speedup.

## Decisions made

- Keep the 3 goals, 56 requirements, 60 decisions and 1 operational risk with their MIDs. Fold needs into the surviving links, keep public formats and procedures as guidance, and locate checks at their executable definitions. Keep all three provisional requirements in Draft.
- Use the lean schema and both lean programs unchanged. Retain the Rust configuration. Index only the install verifier with the basic JavaScript scanner for REQ-RUN-WITHOUT-TOOLCHAIN and ADR-BUNDLED-DOCS. Include it and its ancestor ignore and project files in the validation cache key.
- Require structural proof for ADR-DEBUG-PAUSE-POINT and ADR-TEST-IDLE-PERIOD through the release binary scan. Require behavioral proof for six decisions with testable outcomes. Keep trade-offs without an enforcement field. No waiver or acceptance change.

## Focused evidence

- Base `22604cd`, move `3ba031a`, migration `8f8ac5c`. Read all pages of `item list --limit 100` before and after the migration. Accounted for 253 IDs, 120 unchanged MIDs and 133 retired items. Checked all 24 pages from the index, README and contributor links and the managed Nx block. No missing destinations or changed Nx block bytes.
- `pnpm nx run docs-checks:test` passed 11 tests. `pnpm nx run mara:test` passed 634 with 14 skipped. Cases included `lean::grounding_follows_code_links_but_implements_alone_is_no_check`, `lean::behavioral_checks_allow_verifies_but_structural_checks_require_enforces`, `lean::only_an_accepted_gap_and_a_distinct_accepting_decision_waive_the_exact_subject`, engineering `invariants::requirement_verified` and `readiness::the_worst_result_wins`. `pnpm nx run mara:validate` reported 0 errors and 0 warnings.
- Worktree direct mode on the final project returned 0 errors and 0 warnings for `schema validate` and `project validate`. Both runs of `project fix` reported nothing to fix. File hashes matched. File grounding of `crates/mara/src/cli/init.rs` and grounding of REQ-PROJECT-INIT both returned that requirement and GOAL-ONE-SOURCE.
- Inspected both pages of `enforcement-map` and all three pages of `enforcement-links`. The 116 rows cover 53 accepted requirements and 8 decisions with proof, 52 decisions with no check required, and 3 drafts. The 112 implementation, 124 behavioral and 2 structural links matched the map. No accepted gaps, unavailable checks or waivers. Rust check links resolved to declarations. The install verifier resolved to its two comment lines.
- REQ-TIME-BUDGETS remains provisional and has no proof. REQ-READS-DURING-VALIDATION has CLI and MCP tests for progress during validation and parity with direct mode. They do not measure the draft 20 ms target.
- Independent review, both aggregate gates, release performance and verification of the committed package docs remain with the parent. Leave Live and Perf open until those results are recorded.

## Integration

- The integrated move and migration are 78b6c9a and 09f436b. Claude reviewed 22604cd..a2c0d07. We clarified 31 decisions, restored the recorded release alternatives, removed ambiguous file references from the conversion report and replaced 13 obsolete test labels. We also linked ten operation checks and validated the hand-written example in a fresh lean project.
- At 7641f44 both project fix runs reported no changes. Schema and project validation reported zero errors and warnings. Both init grounding queries returned REQ-PROJECT-INIT and GOAL-ONE-SOURCE. The complete inventory confirmed all 120 surviving MIDs, 133 retirements, 24 reachable pages, no broken links, unchanged Rust configuration and 96 contributor lines outside the unchanged Nx block.
- The 116 map rows and 248 code links agree with the source. Of these links, 112 implement, 134 verify and two enforce. All 53 accepted requirements and eight decisions requiring checks have proof. No waiver or unavailable result. The provisional time budget remains unmeasured.
- pnpm run checks:fast and berth --exclusive pnpm run checks both exited 0 at 7641f44. The 634 selected Mara tests and 11 docs-checks tests passed. Baseline 9d74ad1 and head both passed all 32 selected release tests with two skipped, including cold_counts, growth_per_doubling and the release hook scan. No counter or 2.3× growth violation.
- Both package builds passed. The installed documentation matched the checkout. All 15 installed workflow and file cases passed. As on ecfe932, the extra verify-install target exited 1 only for the same three glibc symbol ceiling failures in locally built artifacts. The release ABI ceiling remains 2.35. No publishing or release run. The operator retains the pre-merge review.
