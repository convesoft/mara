---
title: B. Select engineering explicitly in workflows that need its vocabulary
status: in-progress
type: task
parent: mara-nr89es
created_at: 2026-12-13T16:52:55Z
---

Keep testing engineering semantics when the default changes.

- [x] Branch from the plan on trunk alongside A. Own the engineering fixtures under `crates/mara/tests/{template,code,daemon,mcp}/`. Leave `tests/init.rs`, default selection, prime and help to A and C.
- [x] At Decide, retain REQ-TEMPLATE-ACCEPTANCE-RULES, REQ-TEMPLATE-GATES-PROVE-READINESS, REQ-CODE-MARKER-LINKS and REQ-CLI-MCP-PARITY. No contract change.
- [x] Trace implicit init calls, including the MCP parity workflow that creates a Need, the MCP project helper, daemon parity, code tests and template program tests. Select `--template engineering` where a case requires its vocabulary, file order, gates or views. Keep generic default cases and refusal assertions.
- [ ] **Unit** Run `pnpm nx run mara:test --skip-nx-cache`. Require `an_agent_works_through_mcp_as_through_the_cli`, `every_verification_must_pass`, marker and daemon parity cases to pass. Retain the failure and unavailable cases.
- [x] **Live** In a disposable project run `project init --template engineering`, `schema get need`, `query list` and `project validate` with the worktree CLI. Record the Need declaration, verified gate and clean validation. Confirm the MCP parity case exercises the same explicit option.
- [ ] **Perf** Compare `project_init_counts` with trunk in the full checks. Require zero counted work for explicit engineering and empty at each size and CPU growth at or below 2.3×.

## Summary of Changes

- At 5bd01da, five fixture setups select engineering. The two generic `code add` cases, the existing-file refusal and the browser rejection still use the default.
- `cargo nextest run --package mara --test mcp --test code --test template --test daemon` passed 185 tests. Only `adds_each_catalog_language_from_its_real_repository` was ignored.
- `an_agent_works_through_mcp_as_through_the_cli` passed `--template engineering` to the CLI and `template=engineering` to `project_init` before creating NEED-FAST-ANSWERS. The test compared JSON and files.
- `the_daemon_answers_each_document_operation_as_direct_mode`, `links_markers_as_developers_write_them` and `every_verification_must_pass` passed. The missing-marker cases reported failure after a complete scan and unavailability after an incomplete scan.
- In disposable roots, the worktree CLI in direct mode wrote identical files for `project init` and `project init --template engineering`. On the explicit project, `schema get need` returned `type need` with prefix `NEED-`. `query list --limit 100` listed `verified (gate)` with inputs `candidate` and `verification_result`.
- `project validate` returned `valid=true`, zero errors and zero warnings in both the explicit project and this worktree. Deslop review found no further changes.
- The parent owns the Nx unit run, integrated checks, performance comparison and independent review.
