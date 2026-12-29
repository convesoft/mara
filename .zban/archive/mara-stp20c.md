---
title: Decide whether the release workflow's test keeps its reader of Bash
status: done
type: task
priority: low
tags:
  - slop-audit
  - maintainer
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
closed_at: 2026-12-29T13:41:11Z
---

**Question for the maintainer:** should `packages/mara-npm/tests/workflow.test.ts` keep the code that tells a step that only prints from one that does work?

#378 took the file from 448 to 805 lines. A large part of that is this reader: `onlyPrints`, `onlyFormats` and the expressions above them (lines 55-137). A script that it does not understand counts as one that does work, and each part answers a break that a reviewer got past the test. But it is a small reader of Bash inside a test, and a new form of message in the workflow can fail the test.

Options:

1. Keep it.
2. Replace it with a rule that is cheaper to check, such as one fixed form in which every checked step prints.

## Recommendation

Keep it until it first costs a release change, then replace it.

Checked: read at `40e41cec`.

- [x] Get the maintainer's decision
- [x] For option 2, file the issue that replaces it

## Decision of 2026-12-29

The maintainer chose option 1. The reader stays until it first costs a release change. Whoever meets that replaces it with a fixed form. No code changed.
