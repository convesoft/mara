---
title: User guidance for 0.4.0
status: done
type: task
parent: mara-qzp1gd
created_at: 2026-11-13T22:10:06Z
closed_at: 2026-12-14T18:12:33Z
---

- [x] README: installation of 0.4.0 from `latest` and the first workflow (the prerelease README is mara-397g3g in the rc.1 epic)
- [x] User-facing guidance at the top of each topic page, as the `mara-docs-layout` skill describes
- [x] Migration steps from 0.3.0 on docs/migration.mara.md brought up to date for 0.4.0 (first written by mara-397g3g)
- [x] Agent setup on docs/agents.mara.md: the line for a project's agent instructions, and the hook alternative for clients without MCP
- [x] Rules guidance names the editor support for `.dl`, which is community-only and stale: VS Code `W4RH4WK.souffle-syntax` (highlighting, 2018) and `i-daridis.souffle-lang-server` (2023), plus a `tree-sitter-souffle` grammar
- [x] `SECURITY.md`

Note from the orchestrator, 2026-11-21 (found by the worker of mara-cp1skx): the status paragraph of README.md (line 7) still describes 0.4.0-alpha.1: it says `mara` "does not edit documents yet" and that documents are written by hand. It is wrong since alpha.2 and is rewritten by this issue.

Note from mara-397g3g, 2026-11-22: the README status paragraph is rewritten there for rc.1 (installation from `next`, first steps). This issue brings it to 0.4.0 from `latest`. docs/migration.mara.md now opens with `## Steps` and docs/agents.mara.md with `## Both versions on one machine`; the agent-setup item here (the line for a project's agent instructions, the hook alternative) is still open.

## Decisions made

- Check the npm tags before installing from `latest` and use the exact project dependency for every example. This keeps 0.3.0 off the command path during the transition.
- Continue the README goal in the authoring, retrieval, code, and rules examples. Keep migration recovery and agent setup on their topic pages.
- Use a client-neutral session-start hook that passes the output of `prime` to the agent. Clients that only log output need the instruction line.
- Keep vulnerability details private. GitHub Issues is enabled and private vulnerability reporting is disabled. Follow [GitHub's guidance](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately) to request a private contact without disclosing any details.

## Summary of changes

The [README](../../README.md) walks through the default lean template. The [topic pages](../../docs/index.mara.md) cover the next commands, conversion, agent setup, and editor choices. [Security reporting](../../SECURITY.md) keeps the report private. No operation, item, or MID changed.

## Verification

- Checked npm tags. `latest` was 0.3.0 and `next` was 0.4.0-rc.2. The workflow used the worktree build. The version and MCP tests passed.
- Created a lean project, linked the review requirement to its goal and a code marker, and checked the query, links, validation, and guide output. The engineering gate and explanation showed `not_accepted` for the draft.
- Converted the 0.3.0 documents and configuration from `d7f0e73` in a disposable Git project. Verified all 202 item MIDs, a cross-reference, 36 report entries, and validation before and after cleanup. A second conversion returned `not-a-legacy-project`.
- Checked the Marketplace update dates, grammar repository, GitHub reporting settings, and documentation links.
- Ran `project fix`, `schema validate`, and `project validate`. No fixes, errors, or warnings. Reviewed all six enforcement pages and the relevant check locations. Only the existing draft REQ-TIME-BUDGETS lacks proof.
- `pnpm run checks:fast`, `berth --exclusive pnpm run checks`, and `zban check` passed.
