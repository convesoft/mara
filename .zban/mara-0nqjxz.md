---
title: Three host tests hide the error of a client call that throws
status: todo
type: bug
priority: low
tags:
  - slop-audit
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

When a client call throws before it returns a promise, the child process answers with `promised: false` and the error (`crates/mara/tests/hosts/node/support/library-child.mts:33-38`). Three places assert `promised` first and do not show the answer, so the test fails without that error:

- `crates/mara/tests/hosts/node/support/lockstep.ts:202`
- `crates/mara/tests/hosts/node/library/parity.test.ts:264`
- `crates/mara/tests/hosts/node/library/parity.test.ts:474`

Checked: read at `40e41cec`, not reproduced.

- [ ] Each of the three messages holds the answer, as the assertions beside them do
