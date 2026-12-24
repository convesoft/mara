---
title: "Adopt the latest increment: revise AGENTS.md and run set-up-project-commands"
status: done
type: task
created_at: 2026-12-24T09:47:43Z
closed_at: 2026-12-24T10:06:19Z
---

Goal: agents in this repository work from the current increment skills and from rules that match the project as it is now.

Context: AGENTS.md still described the 0.4.0 rewrite and an orchestrator-driven issue pipeline. Increment now covers grounding, verification, review and reporting, and expects the project's commands in a root `t3.json`.

- [x] Revise AGENTS.md: drop the rewrite notes, the rules increment already covers and the orchestrator pipeline; grant standing permission to push, open a pull request and enable squash auto-merge
- [x] Run `set-up-project-commands` in adopt scope: register the commands in `t3.json` and record them in AGENTS.md
- [x] Run `govern-verification` in adopt scope

## Summary of Changes

- AGENTS.md is rewritten around increment. It drops the rewrite notes and the orchestrator pipeline, and grants standing permission to push, open a pull request and enable squash auto-merge.
- ADR-CI-CHECKS now requires `pnpm run checks:fast` locally before submission. Required CI covers the `wasm32` and optimized checks.
- The workspace version is 0.4.1-rc.3, so a build of `main` differs from the published 0.4.1-rc.2.
- `t3.json` registers `test`, `check` and `check:assumptions`. Uncached results: `test` exit 0 in 92 s with 1,062 nextest and 200 Vitest cases passed; `check` exit 0 in 17 s; `check:assumptions` exit 0 in 16 s.
- Lean template: a fresh `mara project init --template lean` with a build of this commit has the same schema and rule files. `config.toml` differs only in the code-language globs and comment prefixes. `mara code update` reports both grammars up to date.
- Verification adoption: `enforcement-map` lists 72 accepted requirements and 19 accepted decisions with `Enforcement`, none missing proof. `verification-snapshot` returns format 3 with complete code and document scans, 2,447 records and no diagnostics. All comparison and result views are present.

Not done: no faulty-control run of one consequential behavior, and no new requirement. `test:affected` has no registration because it runs whole suites without the nightly coverage baseline. The per-crate JUnit overwrite is mara-d9dqxh.

## Decisions made

- Local submission check is `checks:fast`, approved by the maintainer in the session and recorded in ADR-CI-CHECKS.
- `check:assumptions` is project validation plus `zban check`, the structural checks this repository already runs.

- The workspace version moves to 0.4.1-rc.3 before that release, at the maintainer's request in the session; `docs/distribution.mara.md#release-workflow` records the effect on a live dispatch.
- `.berth.toml` queues `pnpm test` as shared, like `checks:fast`.
