---
title: The coverage selection check has no test of its own
status: todo
type: task
priority: low
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

`scripts/check-coverage-selection.sh` has no test. The other scripts of the coverage baseline have theirs in `packages/mara-npm/tests/coverage-baseline.test.ts`. The script runs only in `.github/workflows/coverage.yml:158`, after a full collection on `main`, so a pull request that breaks one of its checks shows nothing. In #423 its failure message was checked by hand with stand-ins for Cargo and pnpm, and no test stayed.

Checked: read at `40e41cec`. No test names the script.

- [ ] A Vitest test runs the script with stand-ins for Cargo and pnpm: a healthy run passes, and a missing expected case, a differing selection and a failed listing each fail with their message
- [ ] The inputs of `mara-npm:test` in `packages/mara-npm/project.json` name the script
