---
title: Report the failures that nine helpers of the daemon tests hide
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T22:17:48Z
closed_at: 2026-12-25T22:45:35Z
---

Nine helpers under `crates/mara/tests` turn a failed read, signal or command into a result that looks valid. A test can then pass on a value the helper made up, or fail later with another cause. The slop audit found eight of them. The ninth is the loop that pull request 402 fixed in `mara-in-process`.

- [x] `daemon/browser.rs`: `listening` tolerates only a descriptor that was closed after it was listed (`mara-tests-12/f7`).
- [x] `daemon/grammar.rs`: `count` takes only a missing `events` file as no event (`mara-tests-14/f5`).
- [x] `daemon/main.rs`: `finish` fails with the stream and the cause when a pipe cannot be read (`mara-tests-15/f8`).
- [x] `daemon/main.rs`: `signal` fails when the signal is not delivered, and a cleanup during a panic only prints it (`mara-tests-15/f9`).
- [x] `daemon/warm.rs`: `start` requires both warm-up runs to give their expected results (`mara-tests-16/f11`).
- [x] `daemon/watches.rs`: `copy_directory` fails on an entry it cannot list (`mara-tests-17/f2`).
- [x] `support/daemons.rs`: the scan of `/proc` tolerates only processes that ended or refuse the read (`mara-tests-37/f9`).
- [x] `support/derived.rs`: `Reports::all` takes only a missing file as no report (`mara-tests-38/f1`).
- [x] `support/pauses.rs`: `paused` waits only while the marker does not exist.

The change touches test code only. The behavior of `mara` stays the same and no Mara item changes.

## Summary of Changes

All nine helpers report the failure with its cause. A temporary switch in the tests, now removed, made one call fail at each site, on the code of `main` and on the new code.

| Site | What failed | On `main` | Now |
| --- | --- | --- | --- |
| `listening` | Reading a descriptor's link, `EACCES` | Passed | "read "/proc/<pid>/fd/0": Permission denied (os error 13)" |
| `count` | Reading `events` | Failed after 10 s with "no event "load rust"" | "read "<path>/events": Is a directory (os error 21)" |
| `finish` | A byte on stdout that is not UTF-8 | Passed with an empty stdout | "read the stdout of process <pid>: stream did not contain valid UTF-8" |
| `signal` | `SIGSTOP` | Passed | "send signal 19 to process <pid>: Invalid argument (os error 22)" |
| `Stopped::drop` | `SIGCONT` | Passed | The same message for signal 18, only printed when the test already panics |
| `start` in `warm.rs` | `item list`, then `project validate` | Passed | The failed run with its output |
| `copy_directory` | One directory entry, `EIO` | Passed | "list "<path>/docs-away": Input/output error (os error 5)" |
| `Daemons::running` | Opening `/proc`, one entry, `exe` | Passed | "read "/proc": ..." or "read "/proc/<pid>/exe": ..." |
| `Daemons::running` | `environ` | Failed with an empty list of daemons | "read "/proc/<pid>/environ": Input/output error (os error 5)" |
| `Reports::all` | Reading the report file | Failed after 10 s with "the watcher did not derive" | "read "<path>/derived": Is a directory (os error 21)" |
| `paused` | A marker with mode 0 | Failed after 60 s with "mara neither pauses nor ends" | "read "<path>/paused": Permission denied (os error 13)" |

The scan of `/proc` tolerates `ENOENT`, `ESRCH` and `EACCES` for one process. Reading `exe` and `environ` of about 110,000 processes while they ended gave exactly these three. `EACCES` is also what a process of another user gives. The cleanup ends every daemon it can find before it reports a failed read, so one unreadable process leaves no daemon behind. During a panic it writes the error without `eprintln!`, which would abort the test process if stderr is closed.

No caller of `signal` needs `ESRCH`: each signals a daemon that is running or stopped at that point.

## Proof

- `pnpm run checks:fast` passes. The same 1,076 nextest cases, by name, and 253 Vitest cases ran before and after.
- The daemon suite passed 10 times in a row, 90 of 90 each time, beside other suites and builds.
- The suites `code`, `init`, `relink` and `performance`, which include a changed support file, pass.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: tolerating every error of one process in the scan, because an unreadable daemon of the test would again count as none. Ending the cleanup at the first failed read, because the daemons already found would keep running.
