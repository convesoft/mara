---
title: Show no error for the missing dist-tags record of a first release attempt
status: done
type: bug
related:
  - mara-jdhvd3
created_at: 2026-12-23T09:08:37Z
closed_at: 2026-12-23T09:11:20Z
---

Publish of `.github/workflows/release.yml` looks for the artifact `dist-tags-before` of an earlier attempt by name. A first attempt has none, so every successful release shows the error "Artifact not found for name: dist-tags-before", as in [run 51290250313](https://github.com/convesoft/mara/actions/runs/51290250313). `continue-on-error` hides every other download failure too, until the later upload fails on the taken name.

- [x] A first attempt shows no error, and a rerun still keeps the record of the first attempt
- [x] A failed download stops the job at that step

## Summary of Changes

- Publish looks for `dist-tags-before` with `pattern` instead of `name`, and without `continue-on-error`. The action passes a pattern that matches nothing.
- `workflow.test.ts` keeps the step on `pattern` and without `continue-on-error`.
- Rehearsed on GitHub with the copied steps in a temporary read-only workflow ([run 51294267692](https://github.com/convesoft/mara/actions/runs/51294267692)). The first attempt had no download error and uploaded the record. The rerun of the failed job found and kept it. A download with an invalid token failed at the step.

## Decisions made

- None.
