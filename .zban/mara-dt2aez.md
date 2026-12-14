---
title: Make Nx cache keys reflect test and formatting inputs
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-5c83v4
  - mara-c9kja2
  - mara-s6dn0x
discovered_from: mara-rw6rhp
created_at: 2026-11-23T06:49:44Z
---

Goal: a change to any nextest configuration that a `test` task reads changes that task's Nx key, so that no result is restored for a run that the configuration would change. The upstream report has not been verified. This project has no workaround.

Context: with `testRunner = "nextest"`, nx-rust 1.0.0-rc.2 keys `test` with the output of `cargo nextest --version`, `.config/nextest.toml` and every `NEXTEST_*` variable (`ADR-NX-RUST-TASKS`; the nx-rust plugin’s caching guide). Found in the review of mara-rw6rhp:

- `.config/nextest.toml` is a plain Nx file input, which leaves out a file that Git ignores, while nextest still reads it. A developer whose ignored local configuration changes `profile.default.default-filter` can store a pass that is restored for a full run.
- nextest reads its user configuration (the file `NEXTEST_USER_CONFIG_FILE` names, or the per-user default) before the tests run and fails on an invalid one; the key holds the variable's value, not the file's contents.

This repository has no `.config/nextest.toml` and ignores none, so neither affects its checks today.

The fix belongs in the plugin's input declaration, `node_modules/@convesoft/nx-rust/src/graph/inputs.js` of 1.0.0-rc.2 (read-only here), for example a runtime input that hashes both files where they exist.

- [ ] Verify the report to the nx-rust maintainer covers both cases or arrange an authorized report
- [ ] After pinning a fixed release, verify both configuration changes invalidate the task and keep ADR-NX-RUST-TASKS accurate

## mara-5c83v4

Check the cache key for tools on PATH and Git archive settings. Record any deliberate exclusions.

- [ ] Either the key follows what is worth following, or ADR-NX-RUST-TASKS says in one sentence that the tools on `PATH` are not part of it
- [ ] The summary says what was left out and why

## mara-c9kja2

Ask the maintainer whether to isolate formatting checks from user Rustfmt configuration so cache keys cover every file read.

- [ ] The maintainer decides; if yes, an empty root `rustfmt.toml` is committed and ADR-NX-RUST-TASKS says so

## mara-s6dn0x

Keep the decision on JS formatting separate from nextest fixes. Only add an oxfmt check with its cache inputs if the maintainer approves.

- [ ] The maintainer decides whether JS formatting is a local check, and through which target
- [ ] If approved, cache the new target with its declared inputs and run it in `checks`. Keep this work deferred until that decision.
