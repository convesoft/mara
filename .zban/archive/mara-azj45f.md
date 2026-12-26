---
title: Report the failed reads that four test helpers turn into empty results
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:51:53Z
closed_at: 2026-12-25T22:11:19Z
---

Four helpers of the engine and in-process tests hide a failed read. The test then passes on an empty value, or waits 60 seconds and names another cause. One lint exemption silences a lint that does not fire. The slop audit found all five.

- [x] `programs.rs` in `mara-engine`: a `case.json` without a `boundary` array fails with the case's name. An explicit empty array stays valid (`engine-tests-01/f3`).
- [x] `library/write.rs` in `mara-in-process`: the tree walk requires every regular file to be read and records a symbolic link by its target (`small-crates-02/f6`).
- [x] `write_pauses.rs` in `mara-in-process`: the tree walk requires every file to be read (`small-crates-02/f10`).
- [x] `write_pauses.rs`: the pause loop retries only while `paused` does not exist and reports any other read error at once (`small-crates-02/f11`).
- [x] `get_code` in the engine has seven arguments, which Clippy allows, so its `allow(clippy::too_many_arguments)` goes (`engine-src-17/f5`).

The behavior of `mara` stays the same. No Mara item changes. `get_code` belongs to REQ-READ-NODE.

## Summary of Changes

All five findings are applied. A temporary switch in the tests, now removed, made each read fail on the code of `main` and on the new code.

| Finding | What failed | On `main` | Now |
| --- | --- | --- | --- |
| `engine-tests-01/f3` | A copy of `review4/aggregate-proof/case.json` without `boundary` | Passed | "review4/aggregate-proof/case.json: `boundary` is missing or not an array of strings: null" |
| `small-crates-02/f6` | A regular file with mode 0 | Passed | "read <path>/docs/unreadable.txt: Permission denied (os error 13)" |
| `small-crates-02/f6` | `docs/linked` pointed to another directory, with the same modification time | Passed | `follows_no_symbolic_link` fails at its comparison of the trees |
| `small-crates-02/f10` | `two/b.mara.md` with mode 0 | Recorded as empty | "read <path>/two/b.mara.md: Permission denied (os error 13)" |
| `small-crates-02/f11` | `paused` with mode 0 | Failed after 60 s with "the writer neither pauses nor ends" | "read <path>/paused: Permission denied (os error 13)" after 10 ms |

The tolerated cases still pass: the empty array of `review4/qualifiers`, the link to a directory in `follows_no_symbolic_link`, and a `paused` that does not exist yet in `pauses_where_the_write_procedure_says_and_its_checks_hold`.

`mara-engine:lint` and `mara-engine:lint:wasm32` pass without the exemption on `get_code`.

## Proof

- `pnpm run checks:fast` passes, and so do `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32`. The same 1,076 nextest cases, by name, and 253 Vitest cases ran before and after.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: an unconditional read in the tree walk of `library/write.rs`, because `docs/linked` is a link to a directory and cannot be read as a file.

`crates/mara/tests/support/pauses.rs` has the same pause loop with the same hidden read error. This change leaves that file as it is.
