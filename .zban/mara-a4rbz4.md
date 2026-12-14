---
title: User guidance for 0.4.0
status: in-progress
type: task
parent: mara-qzp1gd
created_at: 2026-11-13T22:10:06Z
---

- [ ] README: installation of 0.4.0 from `latest` and the first workflow (the prerelease README is mara-397g3g in the rc.1 epic)
- [ ] User-facing guidance at the top of each topic page, as the `mara-docs-layout` skill describes
- [ ] Migration steps from 0.3.0 on docs/migration.mara.md brought up to date for 0.4.0 (first written by mara-397g3g)
- [ ] Agent setup on docs/agents.mara.md: the line for a project's agent instructions, and the hook alternative for clients without MCP
- [ ] Rules guidance names the editor support for `.dl`, which is community-only and stale: VS Code `W4RH4WK.souffle-syntax` (highlighting, 2018) and `i-daridis.souffle-lang-server` (2023), plus a `tree-sitter-souffle` grammar
- [ ] `SECURITY.md`

Note from the orchestrator, 2026-11-21 (found by the worker of mara-cp1skx): the status paragraph of README.md (line 7) still describes 0.4.0-alpha.1: it says `mara` "does not edit documents yet" and that documents are written by hand. It is wrong since alpha.2 and is rewritten by this issue.

Note from mara-397g3g, 2026-11-22: the README status paragraph is rewritten there for rc.1 (installation from `next`, first steps). This issue brings it to 0.4.0 from `latest`. docs/migration.mara.md now opens with `## Steps` and docs/agents.mara.md with `## Both versions on one machine`; the agent-setup item here (the line for a project's agent instructions, the hook alternative) is still open.
