---
title: Bound evaluation memory and stop runaway jobs without crash records
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-ptq6xc
  - mara-1znn2z
  - mara-x023aa
discovered_from: mara-2dnzjc
created_at: 2026-11-16T20:48:19Z
---

Goal: an evaluation stopped at its memory or output limit, and the `mara` process that the interrupted-write tests kill by `SIGXFSZ`, leave no crash record also where `kernel.core_pattern` names a socket.

Context: mara-2dnzjc gives the Soufflé child, and the tests' `mara` child, a soft core limit of 1 byte where the hard limit allows it (ADR-LIMIT-STOPS-NOT-CRASHES in `docs/rules/decisions.mara.md`, `docs/rules/evaluation.mara.md#evaluation-limits-and-errors`). The kernel checks that limit only for a piped `core_pattern`. A pattern that names a socket (`@@…`, systemd's kernel socket handler on hosts that enable it) ignores it, and systemd-coredump still writes the journal entry, without the core. The two stops are Soufflé's `abort()` after `std::bad_alloc` at `RLIMIT_AS` and `SIGXFSZ` at `RLIMIT_FSIZE`. A piped handler under an inherited hard core limit of 0 also keeps the record; the options below would cover that case too. The mechanism stays inside `limit()` and `spawn_and_wait` in `crates/mara/src/rules.rs` (see the Linux sandbox work in mara-ptq6xc).

Options, not chosen:
- Ignore `SIGXFSZ` in the child and read the output limit from the file sizes: an ignored signal survives `exec`, the write fails with `EFBIG`, and a file whose size reached `output_bytes` means `Limit::Output`.
- Make the Soufflé child non-dumpable from inside: a small patch that `scripts/build-souffle.sh` applies, since `PR_SET_DUMPABLE` set before `exec` is reset.
- A cgroup memory limit (`memory.max`): the kernel then ends Soufflé with SIGKILL, which is never recorded; it needs a delegated cgroup.
- For the tests: stop `mara` in the "Killed" cases of the interrupted-write tests with a signal that does not dump core.

- [ ] Choose an option for each stop, record it in ADR-LIMIT-STOPS-NOT-CRASHES and `docs/rules/evaluation.mara.md#evaluation-limits-and-errors`, and implement it
- [ ] Check on a host whose `core_pattern` names a socket: `cargo test` followed by `coredumpctl list --since <start of run>` shows no new `souffle` or `mara` entry

## mara-1znn2z

Bound memory used by Mara itself when decoding up to 64 MiB per output. Retain all size, encoding, row and type checks, including null for zero-column rows.

- [ ] Deserialize the rows directly into `Vec<Vec<Value>>` (or stream them), keeping every check of `read_output`

## mara-x023aa

Test a gradual memory-limit stop under load and check for crash records separately from allocation failures.

- [ ] Choose a gradual growth case that reaches the memory limit before the timeout even under load. Explain it in the test. Keep production limits unchanged and test hooks out of release builds.
- [ ] Add the test; it passes repeatedly on `ubuntu-22.04` x64 under load

See REQ-INTERRUPTED-EDIT-LOSES-NOTHING, ADR-GENERATED-JSON-IO, REQ-PROGRAM-FAULTS-REPORTED.
