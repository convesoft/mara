---
title: Report the failures that nine helpers of the daemon tests hide
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T22:17:48Z
---

Nine helpers under `crates/mara/tests` turn a failed read, signal or command into a result that looks valid. A test can then pass on a value the helper made up, or fail later with another cause. The slop audit found eight of them. The ninth is the loop that pull request 402 fixed in `mara-in-process`.

- [ ] `daemon/browser.rs`: `listening` tolerates only a descriptor that was closed after it was listed (`mara-tests-12/f7`).
- [ ] `daemon/grammar.rs`: `count` takes only a missing `events` file as no event (`mara-tests-14/f5`).
- [ ] `daemon/main.rs`: `finish` fails with the stream and the cause when a pipe cannot be read (`mara-tests-15/f8`).
- [ ] `daemon/main.rs`: `signal` fails when the signal is not delivered, and a cleanup during a panic only prints it (`mara-tests-15/f9`).
- [ ] `daemon/warm.rs`: `start` requires both warm-up runs to give their expected results (`mara-tests-16/f11`).
- [ ] `daemon/watches.rs`: `copy_directory` fails on an entry it cannot list (`mara-tests-17/f2`).
- [ ] `support/daemons.rs`: the scan of `/proc` tolerates only processes that ended or refuse the read (`mara-tests-37/f9`).
- [ ] `support/derived.rs`: `Reports::all` takes only a missing file as no report (`mara-tests-38/f1`).
- [ ] `support/pauses.rs`: `paused` waits only while the marker does not exist.

The change touches test code only. The behavior of `mara` stays the same and no Mara item changes.
