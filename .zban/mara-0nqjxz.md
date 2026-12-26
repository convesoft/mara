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

With a daemon client, `lockstep.ts:200` fails even earlier: it calls `after` of `servedBy` (`parity.test.ts:90-109`), which asserts the count of requests that the daemon answered, and a call that threw sent none. `after` must still run, because it makes `mara` executable again.

Checked: read at `40e41cec`, not reproduced.

- [ ] Each of the three messages holds the answer, as the assertions beside them do
- [ ] With a daemon client, a call that throws also fails with its error and not only with the count of requests, and `mara` is executable again afterwards
