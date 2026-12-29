---
title: Serve the Unix daemon wire protocol and lifecycle in Blood
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:35:09Z
closed_at: 2026-12-29T11:57:47Z
---

Port caller context, socket naming and permissions, peer and version checks, locks, frames, first-call and restart behavior, signaling, deadlines, heartbeat, stop and idle exit. Use typed dispatch and no Rust subprocess fallback. Keep a request failure isolated from other callers.

Mara items: ADR-ON-DEMAND-DAEMON, ADR-DAEMON-PER-VERSION, REQ-FIRST-CALL-IN-PROCESS, REQ-NEVER-STALE, ADR-PORT-HOOKS.

Check in disposable projects. Run real multi-client start and restart, framing, caller, lost-daemon, stop, idle and stale socket cases. Verify descriptor and process cleanup, invalid frames, recovery and no additional work on a direct first call. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-CALLS. Verify the supervisor retains cleanup records when a request traps. Forty controlled failures in a preliminary trial left 80 open descriptors and 40 unreaped children. Do not solve this by accepting process exit.

## Evidence

- `dev verify daemon`: 90 of 90 checks. The debug and release programs answer as `target/debug/mara` in the same cases, and 8 injected faults are found.
- After 40 trapped requests, and after 40 failed ones, the daemon holds the 6 descriptors, 3 threads and 0 children that it held before.
- `dev verify blood`, `dev verify blood-cli`, `dev blood check`, `dev blood test` and `dev checks` pass. Of the Rust `daemon` suite, the 6 tests that need only the daemon's commands pass with `MARA_BIN` set to the port.

## Approaches ruled out

- `blood/fixture` as a member of the workspace: Blood then gives the `main`s of `mara` no access to the host, which breaks the probes of `dev verify blood` and `dev verify blood-cli`. `reference/daemon.mjs` adds it in its copies.
- A second check of origins in `mara.daemon`: `mara.cli` has the only one.
- Starting a daemon for `--http` without its listener: it is refused as unavailable until mara-9dg99c.

## Later fixes to the check

- A run that hangs or is interrupted kills its daemons and removes its directories. Shown with an added case that never ends, and with SIGTERM.
- The case of a daemon that closes every connection reads the request first. Without that, Rust itself answered with either `Broken pipe` or `Connection reset by peer`, and one run in the set failed for it.

## Joined with the MCP server

- On 31a2f96f: `dev verify blood` 141 of 141, `dev verify daemon` 90 of 90, `dev verify mcp` 226 of 226, `dev verify blood-cli` 0 differences, `dev blood test` 285 tests, `dev blood check` and `dev check` exit 0.
- Both servers use one step export, one project selection and one function that runs operations.
- What the daemon starts has the default action for SIGPIPE, as in Rust. Without the reset, its test fails.

Ruled out: `client_tests.blood` among the host tests. Blood takes `Env.Fixed` for a use of the host, so the one test that provides it stands in `runtime_tests.blood`.

## Independent of `/proc`, the caller's streams and read permission

- The working directory and canonical paths come from `getcwd` and `realpath` of libc, as in Rust. Errors for a removed, blocked or overlong directory and for a missing `/proc` are those of Rust.
- A start without standard input no longer overwrites the lock's descriptor: the program opens `/dev/null` first.
- The build is read with `stat` of `/proc/self/exe`, so a program of mode 0111 serves too.
- `dev verify daemon` has 3 new cases for both builds, 96 checks in all. All 3 fail on the program before.

## Digest (from mara-4q8znw)

`Build::key` in `crates/mara/src/daemon.rs` hashes four parts with `KeyHasher.unnamed()` and `bytes` of `blood/engine/digest.blood`: the version, the raw bytes of the canonical path of the executable, its size in decimal digits, and its modification time as `<seconds>.<nanoseconds>` with nine digits after the point. The key is the digest's text. `dev verify digest` compares the form of the stream, not these four values: check them against the runtime directory that the Rust executable makes.
