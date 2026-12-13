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

- [ ] Wait for A and B. Own `crates/mara/templates/lean/`, CLI init and guide sources, affected init, prime, host, MCP, rules and performance tests, `crates/docs-checks/tests/template.rs`, README and the affected project, agent, template, index and verification items. Leave the root project on engineering for this unit.
- [ ] At Decide, revise REQ-PROJECT-INIT in place and lock REQ-AGENT-GUIDE, REQ-CLI-MCP-PARITY, REQ-REFUSED-EDIT-CHANGES-NOTHING, ADR-STATIC-AGENT-GUIDE and ADR-INIT-NOTE-WITHOUT-PROJECT. Specify lean enforcement and grounding as observable requirements. Keep DES-PROJECT-INIT and VER-PROJECT-INIT accurate until D.
- [ ] Embed only `schema.toml`, `config.toml`, `rules/invariants.dl` and `rules/grounding.dl` from `/home/araketski/Work/github.com/araketski/increment/mara-template/` at `11260737b5c1cb282dea23c8d013ebce118180a4`. Compare bytes at import. Tests must run without that checkout. Preserve config-last writes, existing-file and symlink refusals, cleanup, created-file order and invalid-option diagnostics.
- [ ] Update CLI and MCP onboarding, including the static guide's Need example. Exercise a hand edit the new default accepts. Retain schema-independent guidance and the existing engineering gate tests. Review the changed interaction with the operator.
- [ ] **Unit** Run `pnpm nx run docs-checks:test` and `pnpm nx run mara:test`. Test all three shipped schemas directly. With code indexing enabled, prove that implements alone fails, verifies satisfies behavioral checks, structural requires enforces, and pure decisions need no proof. Only an accepted verification-gap threatening the exact subject with a distinct accepting ADR can waive it. Reject self-acceptance, operational, draft and unrelated waivers.
- [ ] **Live** Run `project init` in four empty roots with omitted, lean, engineering and empty options. Compare created lists and bytes for the first two. Run `schema validate` and `project validate` on all four. Confirm CLI and MCP parity, an untouched tree after refused re-init and exit 2 for an unknown template. Exercise `query view grounding --id REQ-EXAMPLE`, `query view file-grounding --input path=src/` and `query view enforcement-map` on a marked lean fixture. Record expected IDs and a failing validation after removing its sole check.
- [ ] **Perf** Extend `project_init_counts` to omitted and all named templates. Require zero counted work. Compare `project_init_growth_per_doubling` with trunk via the epic's release probe. Fail above 2.3×.
