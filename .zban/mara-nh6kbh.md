---
title: No test covers Verify install and Dry run in a live run that reuses a dry run
status: todo
type: task
priority: low
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

In a live run in which Prepare found a dry run, Verify install and Dry run must be skipped with the builds. The tests `<job> runs only after <jobs> passed` in `packages/mara-npm/tests/workflow.test.ts:465-488` never set `dryRunId`, so they cover only runs that found none. A condition that starts Dry run when `dry_run_id` is set passes them. Such a Dry run would find no packages of its own run and fail, and Publish would then stay off. So the release would stop and nothing wrong would be published.

Checked: reproduced at `40e41cec` in a scratch clone. With such an `if` on `dry-run` all 279 Vitest cases pass. What the release would then do is read from the workflow, not run.

- [ ] Both jobs are tested with `dryRunId` set and the builds skipped, and stay off
