---
title: AGENTS.md names outdated counts of test cases
status: todo
type: task
priority: low
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

The Commands table of `AGENTS.md` says that `test` runs 1,095 nextest and 255 Vitest cases, and that `mara` has 777 nextest cases. A run at `40e41cec` has 1,095 nextest and 279 Vitest cases, 800 of the nextest cases in `mara`. The counts move with most pull requests that add a test, so they are often wrong.

Checked: `pnpm run test` in a scratch clone at `40e41cec`, with the counts from its JUnit and Vitest reports. The 55, 67 and about 570 selected cases that the table gives for `test:affected` were not measured again.

- [ ] The table holds counts that match a run, or gives none and names the reports that hold them
