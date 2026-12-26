---
title: The test of the required checks passes when their only step is switched off
status: todo
type: bug
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

`Checks (ubuntu-22.04)` and `Checks (ubuntu-22.04-arm)` in `.github/workflows/ci.yml:75-85` and `:140` each have one step, `Require every job`, which both jobs share through a YAML anchor. With `if: false` on that step the job runs nothing and succeeds, so a pull request with failed jobs could merge. `packages/mara-npm/tests/ci-jobs.test.ts:56-74` checks the `if` of the job and the `run` and `RESULTS` of the step, but no other key of the step.

Checked: reproduced at `40e41cec` in a scratch clone. With `if: false` on the step all 279 Vitest cases pass.

See ADR-CI-CHECKS in `docs/decisions.mara.md`.

- [ ] The test fails when the step has a key other than `name`, `env` and `run`, such as `if` or `continue-on-error`
- [ ] The test fails when the job itself has `continue-on-error`
