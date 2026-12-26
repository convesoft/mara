---
title: Report a fault when Mara cannot read what Soufflé printed
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:27:14Z
closed_at: 2026-12-26T08:34:02Z
---

When Mara cannot read what Soufflé printed, an evaluation goes on with empty or partial text. A warning that Soufflé printed there is a fault of the program, so such an evaluation can pass. Report the failed read as a fault. In the sandbox tests, a helper whose own setup fails counts as a child that the sandbox stopped. Make the tests fail there.

This is the unit `fix-rules-streams` of the cleanup audit, with the findings `mara-src-17/f6`, `mara-src-18/f9` and `mara-src-20/f6`.

The fix implements REQ-UNAVAILABLE-NOT-PARTIAL and REQ-PROGRAM-FAULTS-REPORTED, and REQ-EXPLAIN-OUTCOMES for a run that had already answered. The fault is the existing fault of the host, reported as `program-fault`.

- [x] Report an unreadable stream file as a fault of the host in both kinds of run. Keep the 64 KiB cap, and keep reading a file that was never created as empty.
- [x] Decide the read error of the console's standard output in `explain.rs`.
- [x] Make the sandbox tests reject a helper whose setup failed.
- [x] Compare rows, proofs and exit statuses with `main`.

## Summary of Changes

- An unreadable stream file is now a fault of the host: "cannot read what Soufflé printed: Permission denied". This holds for `project validate` and for each consumer. A run in provenance mode that had already answered keeps its rows, names the cause for each row without a proof, and is not kept for the next request.
- The read retries `Interrupted` in the standard library, as before. A stream file that was never created still reads as empty. Mara creates each file it reads before Soufflé starts, so this does not happen in normal work. The cap stays at 64 KiB.
- The sandbox helper ends with the setup step that failed and its cause, which `reported` rejects in both kinds of run.
- `mara-src-18/f9` is skipped with the reason "needs a fault hook". The reader thread would need a new kind of chunk to carry the error of the console's standard output, and a reply that hands it to the console. No input makes that read fail.

Proof:

- `what_soufflé_printed_that_cannot_be_read_is_a_fault_that_names_the_cause` runs `project validate` and `query report` under umask 0400. The old code said "Soufflé failed without a message".
- `a_stream_that_cannot_be_read_is_a_fault_and_never_rows` and `standard_error_that_cannot_be_read_after_the_rows_leaves_them_unexplained` put a directory in place of the stream file. The old code returned the rows, and "Soufflé ended before it explained the row".
- With the helper's `open` and `pipe` broken, all sandbox tests passed on the old code. On the new code the write, execute, signal and provenance tests fail and name the step. The same holds for a broken `fstat`, a short write and a copy that cannot be created.
- The base and this change gave equal output, proofs and exit status for 2,122 of 2,126 commands over 346 projects: the probe and trial programs, the shipped templates, and the projects that the `programs` and `template` suites write. The other four run one program that reaches its time limit of 1 s and its memory limit at about the same time. The base itself gave both faults for it. The same comparison found 81 differences in a build that drops what Soufflé printed.
- `pnpm run checks` passed with 1,081 nextest cases, three more than the base, and with both `wasm32` checks and the performance test.

Ruled out: reporting a missing stream file, because the task keeps that case, and a debug hook that makes a read fail, because a new hook is the maintainer's to decide.

Seen and left alone: under a umask that takes the owner's right to read, Mara cannot remove the evaluation's private directory and leaves it in the temporary directory.
