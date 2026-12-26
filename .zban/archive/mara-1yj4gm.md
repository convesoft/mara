---
title: Report failed reads around the code commands with their cause
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T23:22:48Z
closed_at: 2026-12-26T07:57:58Z
---

A failed read must not turn into a result that looks valid. The audit found five such places around the `code` commands: three helpers of the `code` test suite and two places of the product.

Mara item: REQ-WARN-OUTDATED-PIN. `project validate` cannot give the warnings it requires when the catalog does not load, so it must not answer as if no pin were outdated.

- [x] `mara-tests-03/f1`: the cache walker and the two negative checks of `tests/code/add.rs` fail on every error but a missing cache.
- [x] `mara-tests-07/f6`: `grammar_threads` of `tests/code/grammar.rs` skips only a thread that has ended (`NotFound`, or `ESRCH` once its file is open).
- [x] `mara-tests-08/f3`: `Project::tree` of `tests/code/main.rs` tolerates `PermissionDenied` only at the path that the test made unreadable.
- [x] `mara-src-03/f10`: `project validate` reports `io-error` at the first pin when a pinned project's catalog cannot be read, with the code that `code add` and `code update` give.
- [x] `mara-src-04/f2`: decide whether an accepted item covers a proxy variable that is not UTF-8.

## Summary of Changes

Four findings are applied. The fifth, the proxy variable, is the maintainer's to decide in mara-56dyfj: only page text states the rule, and the fix would refuse a `code add` that succeeds today.

| Finding | Provoked failure | Before | After |
| --- | --- | --- | --- |
| `mara-tests-03/f1` | `.cache` is a regular file | an empty cache | `list <home>/.cache: Not a directory (os error 20)` |
| `mara-tests-03/f1` | `.cache/mara` with mode 0 | the test query is absent | `examine <home>/.cache/mara/tests: Permission denied (os error 13)` |
| `mara-tests-07/f6` | a directory read in place of `comm` (temporary switch) | no grammar thread | `read /proc/<pid>/task/<tid>/fd: Is a directory (os error 21)` |
| `mara-tests-08/f3` | a file, then a directory, with mode 0 that no test named | empty bytes, an absent subtree | `read <project>/a.txt: Permission denied (os error 13)`, the same for `<project>/d` |
| `mara-src-03/f10` | `MARA_TEST_GRAMMAR_CATALOG` names a missing file | `project validate` answers without a word about the catalog | `.mara/config.toml:<line>: error[io-error]: cannot read the test catalog <path>: No such file or directory (os error 2)` |

Tolerated cases that remain:

- **No cache yet.** `add::refuses_a_file_that_is_no_valid_module_and_an_unusable_proxy` lists a cache that was never created.
- **A thread that has ended.** The new `grammar::a_thread_that_has_ended_has_no_name` covers `NotFound`. A temporary test showed that reading `comm` after its thread ended gives `ESRCH`.
- **A path that a test hides.** `Project::while_unreadable` names it. Four tests in `edits.rs` and `facts.rs` use it. `unchanged` still compares the modification time.
- **A project without a pin.** It does not read the catalog. The new `update::a_catalog_that_cannot_be_read_fails_the_validation_of_a_pin` covers both sides and fails on the old code.

Proof:

- `pnpm run checks:fast` passes. 1,331 tests became 1,333 (1,080 nextest and 253 Vitest), with no name lost and the two tests above added.
- `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.
- `verification-changes` and `test-changes` against e568fbb1 give only their complete rows.

Ruled out:

- Tolerating `PermissionDenied` for the whole tree, or every path with mode 0. Either would hide a file that Mara itself made unreadable.
- Ending `project validate` with a failure when the catalog cannot be read. The first review showed that this drops the other problems of the project, against REQ-REPORT-EVERY-PROBLEM. The error is now one diagnostic among them, and the new test requires both.
