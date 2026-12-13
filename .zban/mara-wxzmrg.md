---
title: D. Migrate Mara's own documents, Rust evidence and agent workflow together
status: in-progress
type: task
parent: mara-nr89es
blocked_by:
  - mara-14r1ad
created_at: 2026-12-13T16:52:55Z
---

Keep one valid project at the landing commit. The old schema cannot express code verifies or enforces. Lean cannot read the old types and relations.

- [ ] Wait for C. Own `.mara/`, `docs/**/*.mara.md`, the affected Rust comments and proof cases under `crates/`, AGENTS.md, README and links to removed pages. Do not recast engineering test data or change the shipped engineering template.
- [ ] At Decide, retain REQ-STABLE-IDENTITY, REQ-SOURCE-IS-PUBLISHED-FORM, REQ-CODE-MARKER-LINKS, REQ-VALIDITY-COVERS-WHOLE-PROJECT, ADR-BUNDLED-DOCS and ADR-NX-RUST-TASKS. Page through `--format json item list --limit 100`. Map every old ID to a surviving ID and MID, guidance, executable proof or an explicit removal reason. Include items added by C.
- [ ] Work by subject with the worktree CLI. Use mara-docs-layout, technical-writing and unslop. Keep concise user instructions, public formats, failure behavior, migration, packaging, enforcement and engineering opt-in reference. Preserve durable goals, observable requirements, non-obvious decisions and active risks. Preserve genuine drafts. Resolve inbound links before deletion. Use `item move` for surviving moves in a separate move-only commit with index and link repairs.
- [ ] Remove DES, EVD, NEED, TERM, SCN, VER and VAL as item types, redundant prose, all seven verification pages and the inline VER-TEMPLATE-CASES. Preserve the behavior that their tests protect. Repair relative links, index entries and stale references to removed contracts.
- [ ] Replace the root schema and rules with C's lean files. Remove knowledge, readiness and risk-matrix programs from the root only. Preserve `docs/**/*.mara.md`, `crates/**/*.rs`, both Rust prefixes, grammar 0.24.2 and the full blake3 checksum from the base. Replace old bases and strict links with valid lean relations.
- [ ] Mark boundary implementations and actual structural or behavioral checks on surviving REQ or ADR IDs. Check grammar-derived relations, including tests. Do not count strings as markers. Add a missing check where possible. Bring genuine gaps and their separate accepting decisions to operator review. Never lower acceptance or invent a waiver to clear validation.
- [ ] Replace engineering-only instructions and broken pointers in AGENTS.md. Keep the worktree binary, direct mode, Nx environment, frozen install, both check commands, Berth, safety, tracking and integration rules. Preserve the managed Nx block byte for byte. Keep at most 120 other lines and at most 60 README lines.
- [ ] **Unit** Run `pnpm nx run docs-checks:test`, `pnpm nx run mara:test` and `pnpm nx run mara:validate`. Require the C enforcement cases and retained engineering cases to pass. Compare the ID map against paged results. Require zero missing survivor MIDs, removed item types or broken navigation links.
- [ ] **Live** With the worktree binary run `project fix`, `schema validate`, `project validate` and a second fix with no new diff. Require zero errors. Inspect all pages of `query view enforcement-map` for accepted obligations. Require zero unexplained gaps or unavailable checks. Verify `query view file-grounding --input path=crates/mara/src/cli/init.rs` and `query view grounding --id REQ-PROJECT-INIT` return the expected intent. Follow README and index links in the committed package docs. Record the review of retained contracts and gaps.
- [ ] **Perf** Compare the existing validation work counters and CPU scaling with trunk on the fixed corpus. Require zero counter regressions and growth at or below 2.3×. A smaller docs tree alone proves no speedup.
