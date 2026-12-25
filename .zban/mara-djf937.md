---
title: Hold each repeated helper and block of the code suite once
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:49:01Z
---

Outcome: the `code` suite of `crates/mara/tests` holds each repeated helper and each repeated block once, and every test still fails in each case in which it failed before.

Unit `merge:mara-tests/code` of the slop audit. Findings: mara-tests-03/f3, mara-tests-04/f2, mara-tests-05/f1, mara-tests-06/f3, mara-tests-06/f4, mara-tests-06/f5, mara-tests-06/f6, mara-tests-06/f7, mara-tests-06/f8, mara-tests-07/f3, mara-tests-07/f4, mara-tests-07/f5, mara-tests-08/f4, clones-04/f6.

Test code only. No Mara item changes and no `@mara` marker moves.

- [ ] Log what each child process is given and returns before the first edit
- [ ] Merge the findings that the code still confirms
- [ ] The log after the last edit equals the first
- [ ] A break of each shared helper fails a named test, or the gap is recorded
