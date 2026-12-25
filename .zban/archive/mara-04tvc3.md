---
title: A hosts test fails when Vitest's watchdog outlives its run
status: done
type: bug
priority: low
discovered_from: mara-xfx1cp
created_at: 2026-12-25T15:09:25Z
closed_at: 2026-12-25T18:56:48Z
---

## Goal

A hosts test passes when its Vitest run passed and left only a process that ends by itself.

## Context

In [attempt 2 of run 51794411759](https://github.com/convesoft/mara/actions/runs/51794411759/attempts/2) on arm64, `mara::hosts browser_unavailable` failed although its 10 Vitest cases passed. The check at `crates/mara/tests/hosts/node.rs:139` found a process named `vitest-watchdog` that still named the test's directory right after `vitest run` returned.

The test verifies REQ-UNAVAILABLE-NOT-PARTIAL. No file of the repository names that process, so Vitest 5.1.2 or one of its dependencies starts it (inferred). Seen once. None of the 15 failed CI runs of the 30 days to 2026-12-25 shows it.

Found while measuring mara-xfx1cp. The run was a measurement of a layout that was not kept, and the failure does not depend on the layout: the test ran alone in its process.

## Tasks

- [x] Decide whether the check waits for that process to end or leaves it out by name
- [x] Show with a repeated run that the check no longer fails on it

## Summary of Changes

`Host::run` in `crates/mara/tests/hosts/node.rs` leaves Vitest's watchdog out of the processes that it reports. Every other process that names the test's directory still fails the test, with no grace period.

### Cause

- Vitest 5.1.2 starts `dist/workers/watchdog.js` with its first worker (`startWatchdog` in `dist/chunks/index.6pLw0FLK.js`) and passes on its own environment, which names the test's directory. The process kills the workers with `SIGKILL` if Vitest's main process dies.
- It ends when its channel to the main process closes. `stopWatchdog` closes the channel at the end of a run but does not wait for the process, which is also unreferenced. So the watchdog can outlive `vitest run`, and that state is legitimate. The check was wrong to count it.
- The job log (160148730125, arm64) shows one process left, titled `vitest-watchdog`, and no other. That it was only slow to be scheduled there is inferred.

### Evidence

- Natural reproduction with the unmodified Vitest and a trivial module, six runs at a time on one core: 10 of 669 runs left a process. It was gone at most 1.1 s later, and none stayed. The command line, printed in full for the last 7, was the watchdog's each time. With a module of 1 s, eight at a time: 2 of 469. Without contention: 0 of 436.
- In 3 of those 7 the watchdog had not yet set its title, so its command line still named its script. The check therefore knows both forms. This was seen only with the trivial module.
- The real test did not fail in 59 contended runs of `library_types` before the fix. The failure of the real test is therefore simulated: `SIGSTOP` held the watchdog until the test ended. `browser_unavailable` and `library_types` then failed before the fix with the message of CI, and passed after it.
- After the fix, 80 contended runs of `library_types` and 40 of `browser_unavailable` passed.
- With temporary edits, since reverted, `library_daemon` failed on a `mara` daemon left running and `library_types` on a `sleep 2`, each with the watchdog held at the same time.

### Decision

Leave it out by name. The watchdog is no code under test, so waiting for it proves nothing about REQ-UNAVAILABLE-NOT-PARTIAL. A wait needs a deadline, which a busy runner can miss. A wait for every process would also hide a short-lived one of the code under test.

### Ruled out

- A leftover worker, browser or daemon: the log names only the watchdog.
- Ending it with the check's `SIGTERM`: the watchdog ignores that signal.
- Matching the title alone: it misses a watchdog that has not set it.

### Proof

`pnpm run checks:fast` exits 0, which includes the 10 hosts tests, `mara project validate` and `zban check`. `mara project fix` and `mara schema validate` are clean. Not run: arm64 and macOS.
