---
title: B. Select engineering explicitly in workflows that need its vocabulary
status: in-progress
type: task
parent: mara-nr89es
created_at: 2026-12-13T16:52:55Z
---

Keep testing engineering semantics when the default changes.

- [ ] Branch from the plan on trunk alongside A. Own the engineering fixtures under `crates/mara/tests/{template,code,daemon,mcp}/`. Leave `tests/init.rs`, default selection, prime and help to A and C.
- [ ] At Decide, retain REQ-TEMPLATE-ACCEPTANCE-RULES, REQ-TEMPLATE-GATES-PROVE-READINESS, REQ-CODE-MARKER-LINKS and REQ-CLI-MCP-PARITY. No contract change.
- [ ] Trace implicit init calls, including the MCP parity workflow that creates a Need, the MCP project helper, daemon parity, code tests and template program tests. Select `--template engineering` where a case requires its vocabulary, file order, gates or views. Keep generic default cases and refusal assertions.
- [ ] **Unit** Run `pnpm nx run mara:test --skip-nx-cache`. Require `an_agent_works_through_mcp_as_through_the_cli`, `every_verification_must_pass`, marker and daemon parity cases to pass. Retain the failure and unavailable cases.
- [ ] **Live** In a disposable project run `project init --template engineering`, `schema get need`, `query list` and `project validate` with the worktree CLI. Record the Need declaration, verified gate and clean validation. Confirm the MCP parity case exercises the same explicit option.
- [ ] **Perf** Compare `project_init_counts` with trunk in the full checks. Require zero counted work for explicit engineering and empty at each size and CPU growth at or below 2.3×.
