---
title: Report the failures that the hosts tests and Soufflé's browser worker hide
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T12:52:29Z
closed_at: 2026-12-26T12:54:13Z
---

Five places catch every error and go on, so a reader sees another cause, a hang or a pass. Each keeps the one case it tolerates on purpose and reports the rest.

- [x] `packages/mara-browser/souffle-worker.js`: a failure to collect the output after exit status 0 is a fault of the host that names the file and the cause. Until now validation said that Soufflé wrote no such file. A run that failed or hit a limit keeps its own cause, also when the instance has no filesystem.
- [x] `crates/mara/tests/hosts/node.rs`: the scan for leftover processes fails on an unexpected error of `/proc` and on a failed `ps`. A process that ended, or that another user owns, stays tolerated.
- [x] `crates/mara/tests/hosts/node/library/daemon.test.ts`: waiting for the writer's pause retries only while the file is missing. The cleanup releases the daemon before it closes the client, because the client waits for its call and the failure would otherwise never be printed.
- [x] `crates/mara/tests/hosts/node/support/hosts.ts`: only a missing hash file means a fixture without hashes.
- [x] `crates/mara/tests/hosts/node/support/library-child.mts`: a call that throws before it returns a promise answers with its error.
- [x] `daemon.test.ts` starts the daemon without asking first whether it runs, because `mara daemon start` already does nothing then.

## Ground of the product fix

The ground is page text, not an item. The browser limits in `docs/rules/evaluation.mara.md` say: "A worker that cannot be started, a module that cannot be loaded or compiled, and a worker that fails are each a fault of the host for the run." The failure leaves through the existing `{ fault }` reply of the worker, which the case "Soufflé instantiation fails with missing imports" already drives. No input that works today is refused.

Audit findings: npm-01/f11, mara-tests-19/f7, node-host-tests-02/f8, node-host-tests-02/f9, node-host-tests-04/f1, node-host-tests-04/f7.

## Summary of Changes

All six places are changed. `limits.test.ts` has one new case: the real Soufflé module exits with status 0, its first instance cannot read a file, validation reports the fault, the edits stay and the next evaluation works. On the old worker that case fails with "Soufflé wrote no such file". It has no marker, because its ground is page text.

Each failure of the test code was provoked by a temporary switch on the old and the new code. The old code passed (`/proc`, `ps`), showed mismatched hashes (hash file), hung for more than four minutes (pause) or answered without the error (thrown call). The new code names the path or the error each time.

Proof: `pnpm run checks:fast` passes with 1,095 nextest and 269 Vitest cases, the same names and results as at the base. `verification-changes` and `test-changes` return only their `complete` rows.

Ruled out:

- Removing the catch in the worker. An instance that ran out of memory before its filesystem existed must keep reporting the memory limit.
- Passing the filesystem's error on as it is. It holds a number and no message, so the fault would read `[object Object]`.
- A `ps` message with what `ps` printed on standard output. It holds the environment of other processes.

The `ps` branch compiles only outside Linux. It was built and run on Linux with its `cfg` switched for the test, where the `ps` of Linux refuses the options.
