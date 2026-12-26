---
title: Report the failed reads and exits that five test helpers of authoring, mcp and relink hide
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T08:00:07Z
closed_at: 2026-12-26T08:24:09Z
---

Five places in the `authoring`, `mcp` and `relink` suites hide a failed read or a bad exit of `mara`. The test then goes on with a made-up answer, or waits 120 seconds and names another cause. The slop audit found all five.

- [x] `authoring/main.rs`: `Project::tree` fails with the path and the cause when it cannot read a file or its modification time (`mara-tests-01/f9`).
- [x] `authoring/pauses.rs`: `run_paused` retries only while `paused` does not exist and reports any other read error at once (`mara-tests-01/f12`).
- [x] `mcp/parity.rs`: the session that refuses an undeclared parameter of every tool must end with success (`mara-tests-21/f9`).
- [x] `relink/main.rs`: `Project::any_problems` requires the exit status that belongs to the report's `valid` field (`mara-tests-33/f5`).
- [x] `relink/main.rs`: `Project::tree` records a symbolic link by its target and fails when it cannot read a file (`mara-tests-33/f6`).

Only test code changes. The behavior of `mara` stays the same, and no Mara item changes.

## Summary of Changes

All five findings are applied. Temporary switches in the tests, now removed, provoked each failure on the code of `main` and on the new code.

| Finding | What failed | On `main` | Now |
| --- | --- | --- | --- |
| `mara-tests-01/f9` | A file with mode 0 whose text changed and whose modification time did not | `unchanged` passed | "read <project>/docs/u.txt: Permission denied (os error 13)" |
| `mara-tests-01/f9` | The modification time, replaced by EIO | Not run. `.ok()` made it `None` | "read the mtime of <project>/.mara/config.toml: Input/output error (os error 5)" |
| `mara-tests-01/f12` | `paused` with mode 0 | Failed after 120 s with "neither pauses nor ends" | "read <pauses>/paused: Permission denied (os error 13); mara: Ok(ExitStatus(unix_wait_status(9)))" in under a second |
| `mara-tests-21/f9` | A server that ends with status 1 after a valid stats line | Passed | "mara mcp ended with exit status: 1" |
| `mara-tests-33/f5` | SIGKILL after the whole report | All three tests that validate passed | "mara ended with signal: 9 (SIGKILL)" and the output |
| `mara-tests-33/f6` | A file with mode 0 whose text changed and whose modification time did not | `unchanged` passed | "read <project>/u.txt: Permission denied (os error 13)" |
| `mara-tests-33/f6` | A link that pointed to another directory, with the same modification time | `unchanged` passed | "another target: linked changed" |

The tolerated cases still pass: a `paused` that does not exist yet in both tests of `authoring/pauses.rs`, the link to a directory in `refuses_a_destination_that_would_be_no_input_and_writes_nothing`, and the invalid projects in `leaves_the_problems_it_does_not_edit` and `stops_a_move_at_each_file_in_each_way`.

`Server::finish` closes the server's input and waits for its end before the new assertion, so a failure leaves no server behind. `run_paused` kills the writer and waits for its end before it reports the read error, so the writer does not go on while the test deletes the project. No process of the build was left after the provoked failures.

## Proof

- `pnpm run checks:fast` passes. The suites `authoring`, `mcp` and `relink` run the same 32, 33 and 24 tests, by name, before and after.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: following the link in the tree walk of `relink`, because `linked` points to a directory and cannot be read as a file.
