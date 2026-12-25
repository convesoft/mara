---
title: Remove comment noise, dead code and no-op wrappers from the hosts tests
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:49:46Z
---

Goal: the `hosts` test code under `crates/mara/tests` carries no comment that repeats the code, no dead code, no wrapper that does nothing and no wordy idiom, and every test still proves what it proves today.

Context: a full audit of the repository found 21 mechanical findings in 14 files of `crates/mara/tests/hosts`. This issue applies 20 of them. The guard around `daemon start` in `library/daemon.test.ts` stays, because guard removals have their own pass. Tests of REQ-SAME-RESULT-ON-EVERY-HOST, REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-UNAVAILABLE-NOT-PARTIAL live here. No contract changes.

- [ ] Correct or delete the stale and repeating comments
- [ ] Remove unused exports, options, members and fixture hashes
- [ ] Inline the wrappers and drop the needless conversions
- [ ] Show that the same tests run and no check is lost

The audit also reported bugs in these files, such as loose assertions and swallowed errors. They keep their present behavior here and are other issues' work.
