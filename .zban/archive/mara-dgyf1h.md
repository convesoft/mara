---
title: Report the failed reads and malformed replies that the fix, template and programs test helpers hide
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T07:58:10Z
closed_at: 2026-12-26T08:10:33Z
---

Helpers of three `mara` test suites make up an answer when a read fails or a reply is malformed. The test then passes on an empty value, or waits 120 seconds and names another cause. The slop audit found six places.

- [x] `fix.rs`: the tree snapshot requires every file to be read (`mara-tests-18/f1`).
- [x] `fix.rs`: the pause loop retries only while `paused` does not exist and reports any other read error at once (`mara-tests-18/f9`).
- [x] `template/changes/scan.rs`: `append` keeps what the file holds, also when it is not UTF-8, and names the path when it fails (`mara-tests-40/f1`).
- [x] `template/main.rs`: a reply that is not JSON fails, and `validate` requires the array of diagnostics (`mara-tests-41/f4`).
- [x] `programs/main.rs`: a reply that is not JSON fails, and `diagnostics` requires the array (`mara-tests-29/f5`).
- [x] `programs/main.rs`: the snapshot of the sandbox requires every file to be read (`mara-tests-29/f6`).

Only test code changes. The behavior of `mara` stays the same and no Mara item changes.

## Summary of Changes

All six findings are applied. Temporary tests and switches, now removed, made each call fail on the code of `main` and on the new code.

| Finding | What failed | On `main` | Now |
| --- | --- | --- | --- |
| `mara-tests-18/f1` | A file with mode 0 in the project | Passed | "read <path>/docs/unreadable.txt: Permission denied (os error 13)" |
| `mara-tests-18/f9` | `paused` with mode 0 | Failed after 120 s with "mara did not pause" | "read <path>/paused: Permission denied (os error 13)" after 14 ms |
| `mara-tests-40/f1` | A file that is not UTF-8 | Lost its contents | Keeps its contents and gains the text |
| `mara-tests-40/f1` | A file with mode 0 | A permission error without a path | "append to <path>/docs/other.txt: Permission denied (os error 13)" |
| `mara-tests-41/f4` | The reply of `project init`, cut short | Passed | "the stdout of mara ["project", "init", ...] is not JSON" with the whole output |
| `mara-tests-41/f4` | A validation without diagnostics | Passed | "no array of diagnostics" with the whole run |
| `mara-tests-29/f5` | A reply cut short, and one without diagnostics | Passed | The same two messages, the second at the line of the caller |
| `mara-tests-29/f6` | A file with mode 0 in the sandbox | Passed | "read <path>/unreadable.txt: Permission denied (os error 13)" |

`paused` that does not exist yet stays tolerated, and every test that stops a fix polls before it exists. `append` still creates a missing file.

No reply without JSON needs tolerance. Every caller of `Project::mara` and `Sandbox::mara_with` asks for JSON. The tests that read the human form or end `mara` by a signal start it through `Sandbox::command`. The file made unreadable on purpose and the dangling link in `programs` are in tests that never call `files()`.

A panic in the pause loop leaves nothing behind. Dropping `Paused` ends the writer, and the case "Rename fails" makes its directory writable again on drop. The review found that the first version left a project directory that could not be removed. A read that fails while the directory is not writable showed it, and leaves nothing now. The review also found that a message inside a closure named the line of the helper. The two checks for the array of diagnostics now name the line of the caller.

## Proof

- `pnpm run checks:fast` passes. The same 1,078 nextest cases, by name, and 253 Vitest cases ran before and after.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: a tolerance for an empty reply, because no caller needs one, and a read in `append` that defaults on `NotFound`, because appending needs no read.
