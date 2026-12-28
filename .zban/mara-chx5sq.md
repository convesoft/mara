---
title: Serve the Unix daemon wire protocol and lifecycle in Blood
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:35:09Z
---

Port caller context, socket naming and permissions, peer and version checks, locks, frames, first-call and restart behavior, signaling, deadlines, heartbeat, stop and idle exit. Use typed dispatch and no Rust subprocess fallback. Keep a request failure isolated from other callers.

Mara items: ADR-ON-DEMAND-DAEMON, ADR-DAEMON-PER-VERSION, REQ-FIRST-CALL-IN-PROCESS, REQ-NEVER-STALE, ADR-PORT-HOOKS.

Check in disposable projects. Run real multi-client start and restart, framing, caller, lost-daemon, stop, idle and stale socket cases. Verify descriptor and process cleanup, invalid frames, recovery and no additional work on a direct first call. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-CALLS. Verify the supervisor retains cleanup records when a request traps. Forty controlled failures in a preliminary trial left 80 open descriptors and 40 unreaped children. Do not solve this by accepting process exit.

## Digest (from mara-4q8znw)

`Build::key` in `crates/mara/src/daemon.rs` hashes four parts with `KeyHasher.unnamed()` and `bytes` of `blood/engine/digest.blood`: the version, the raw bytes of the canonical path of the executable, its size in decimal digits, and its modification time as `<seconds>.<nanoseconds>` with nine digits after the point. The key is the digest's text. `dev verify digest` compares the form of the stream, not these four values: check them against the runtime directory that the Rust executable makes.
