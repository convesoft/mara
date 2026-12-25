---
title: Remove comment noise, dead code and no-op wrappers from the hosts tests
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:49:46Z
closed_at: 2026-12-25T15:53:55Z
---

Goal: the `hosts` test code under `crates/mara/tests` carries no comment that repeats the code, no dead code, no wrapper that does nothing and no wordy idiom, and every test still proves what it proves today.

Context: a full audit of the repository found 21 mechanical findings in 14 files of `crates/mara/tests/hosts`. This issue applies 20 of them. The guard around `daemon start` in `library/daemon.test.ts` stays, because guard removals have their own pass. Tests of REQ-SAME-RESULT-ON-EVERY-HOST, REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-UNAVAILABLE-NOT-PARTIAL live here. No contract changes.

- [x] Correct or delete the stale and repeating comments
- [x] Remove unused exports, options, members and fixture hashes
- [x] Inline the wrappers and drop the needless conversions
- [x] Show that the same tests run and no check is lost

The audit also reported bugs in these files, such as loose assertions and swallowed errors. They keep their present behavior here and are other issues' work.

## Summary of Changes

Applied 20 findings in 14 files, 29 lines fewer under `crates/`. No assertion was removed. `Compared.sameFiles` compares the two maps directly instead of JSON copies of them.

Proof:

- `pnpm run checks:fast` passes. `mara:test` ran 779 tests before and after, all passed.
- `verification-changes` and `test-changes` against dd96849d report only their `complete` rows, with 1,252 tests in source on both sides. No `@mara` marker was lost.

Ruled out:

- The guard around `daemon start` in `library/daemon.test.ts` stays. Guard removals have their own pass.
- `sameFiles` still decodes files as UTF-8. The byte-preserving comparison of `Lockstep.run` would change what the test asserts.
- The reported bug that `fixture` in `support/hosts.ts` treats a corrupt hash file as missing sits beside this change and keeps its behavior.
