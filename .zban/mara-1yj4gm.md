---
title: Report failed reads around the code commands with their cause
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T23:22:48Z
---

A failed read must not turn into a result that looks valid. The audit found five such places around the `code` commands: three helpers of the `code` test suite and two places of the product.

Mara item: REQ-WARN-OUTDATED-PIN. `project validate` cannot give the warnings it requires when the catalog does not load, so it must not answer as if no pin were outdated.

- [ ] `mara-tests-03/f1`: the cache walker and the two negative checks of `tests/code/add.rs` fail on every error but a missing cache.
- [ ] `mara-tests-07/f6`: `grammar_threads` of `tests/code/grammar.rs` skips only a thread that has ended (`NotFound`, or `ESRCH` once its file is open).
- [ ] `mara-tests-08/f3`: `Project::tree` of `tests/code/main.rs` tolerates `PermissionDenied` only at the path that the test made unreadable.
- [ ] `mara-src-03/f10`: `project validate` fails with `io-error` when a pinned project's catalog cannot be read, as `code add` and `code update` do.
- [ ] `mara-src-04/f2`: decide whether an accepted item covers a proxy variable that is not UTF-8.
