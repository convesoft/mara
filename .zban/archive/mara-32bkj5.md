---
title: The interrupted move test of the daemon suite fails when the killed daemon's socket still accepts
status: done
type: bug
created_at: 2026-12-25T21:40:32Z
closed_at: 2026-12-25T21:42:43Z
---

## Goal

`writes::a_move_whose_daemon_is_killed_at_its_second_file_is_left_interrupted_and_reported` in `crates/mara/tests/daemon` passes however long the kernel takes to close the socket of the daemon it kills.

## Context

The test failed on `main` in CI run 51848069430, job `native-arm-2`, at commit 02e7a143, with `called Option::unwrap() on a None value` at `writes.rs:180`. The runs of the commits before and after it passed.

The test kills its daemon with `SIGKILL`, waits until `/proc` shows no daemon, and then runs `mara project validate`. The kernel can drop the executable from `/proc` before it closes the listening socket. In that window the client still connects, the connection is reset, and the client fails with `daemon-lost`. Its JSON has `error` and no `diagnostics`, and the exit status is 1, which the test also expects of a validation that reports problems. `Test::leave_stale_socket` in `main.rs` already waits for the socket to refuse a connection, for this reason. This test did not.

The race is in the test since 011a23c6 of 2026-11-20. It verifies REQ-INTERRUPTED-EDIT-LOSES-NOTHING. No product code is involved.

## Tasks

- [x] Reproduce the failure on the code of `main` and read the error that the validation printed.
- [x] Wait for the socket to refuse a connection before the validation, with the loop that `leave_stale_socket` has.
- [x] Print the validation when it has no diagnostics.
- [x] Repeat the reproduction with the change.

## Summary of Changes

`Test::wait_for_stale` in `crates/mara/tests/daemon/main.rs` now holds the wait that `leave_stale_socket` had: until no daemon of the test runs and the socket refuses a connection. The test calls it before its validation. The loop keeps its 5 ms sleep and its deadline. The test also prints the validation when it has no diagnostics, so the next failure of this kind names its cause.

Proof, on a 32-thread x86-64 machine with a load of 17 to 20 from other work:

- The test binary of `414fced3`, with only the message added, ran the test 640 times, 32 at once: 56 runs failed. All 56 printed `daemon-lost` with `its answer could not be read: Connection reset by peer`.
- The same loop with the change: 0 of 640 failed.
- The two tests that call `leave_stale_socket`, 160 runs each, 16 at once: 0 failed.
- `pnpm nx run mara:test --test daemon`: 90 passed. `pnpm run checks:fast`: exit 0.

Ruled out:

- Running the validation with `MARA_NO_DAEMON`. It would pass, but the test would no longer run the command as a user does after a daemon was killed.
- The wait inside `wait_for_no_daemon`. It would need the socket's path from `daemon status`, which can itself reach the dying daemon.
- A cause in pull requests 388 or 389. The failing lines are from 011a23c6, and the test binary of `main` fails without them.

Not changed: a user who runs a command within milliseconds of killing the daemon gets `daemon-lost`. Its message already says that the request was not run again.

Touched Mara IDs: none. The test verifies REQ-INTERRUPTED-EDIT-LOSES-NOTHING and keeps its marker.

## Correction

The last line under "Ruled out" is wrong as written. The build of `414fced3` holds pull requests 388 and 389, so it cannot show that the test fails without them. The measurement that shows it is a build of `41226c6c`, which holds neither: 32 of 640 runs failed, with the panic of the CI run. The conclusion stays: neither pull request is the cause.
