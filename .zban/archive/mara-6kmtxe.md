---
title: Configure Berth to queue fast checks and reserve performance runs
status: done
type: task
created_at: 2026-12-13T14:55:54Z
closed_at: 2026-12-13T15:11:12Z
---

Share command rules across agent hooks and keep machine settings local.

- [x] Add repository rules and verify shared, exclusive and pass-through commands with Berth.

## Summary of Changes

Queued fast checks, builds and ordinary tests in shared slots. Reserved full checks and performance runs for exclusive execution and updated agent guidance. Verified 42 commands in `berth explain` and all three adapters. `zban check` and `pnpm run checks` passed, including 32 release performance tests. Both Soufflé builds used temporary Flex 2.6.4 because the scanner fails to compile with Flex 2.7.9.
