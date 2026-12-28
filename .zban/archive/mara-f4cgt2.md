---
title: Prepare the checks that a port of Mara to Blood must pass
status: done
type: task
priority: high
tags:
  - blood
  - verification
created_at: 2026-12-28T13:23:57Z
closed_at: 2026-12-28T13:31:44Z
---

**Outcome.** Another implementation of `mara` can be held to the checks of the Rust one before any of it is written.

The maintainer plans a port to Blood and asked for its foundation first. The port itself is not part of this issue. Until now the suites could start only the `mara` of the build, and nothing compared an executable with a published release.

Mara items: ADR-PORT-CHECKS, ADR-WRITE-MODEL.

- [x] Run the suites that start `mara`, except `hosts`, against the executable that `MARA_BIN` names.
- [x] Compare an executable with the published 0.4.1-rc.5 through `dev verify cli`.
- [x] Check the order of the write procedure with TLA+ through `dev verify writes`, with each rule removed once.
- [x] Add the skills `verify-mara` and `verify-writes`, and point to them from `AGENTS.md`.
- [x] Compare the verification links and tests with the base commit, and find no loss.
- [x] Pass `dev checks --variant performance` and `dev evidence`.

## Summary of Changes

- `MARA_BIN` names the executable that every suite of `crates/mara/tests/` but `hosts` starts.
- `dev verify cli` compares an executable with the published 0.4.1-rc.5, and `dev verify writes` checks the write procedure with TLA+.
- The skills `verify-mara` and `verify-writes`, two decisions, and pointers in `AGENTS.md`.
- `dev evidence` lists the two standalone checks with their commands. Before, their `verifies` markers failed it as `not_a_test`.

Mara items: ADR-PORT-CHECKS, ADR-WRITE-MODEL.

**Proof**, on 2026-12-28 with 32 threads:

- At commit f25b24eb, `dev check`, `dev test`, `dev assumptions` and `dev evidence` passed: 1,107 nextest and 220 Vitest cases, and 606 linked tests with `pass`.
- `dev verify cli`: 322 of 322 cases match. `dev verify writes`: 828 states hold, and each removed rule breaks its invariant.
- `dev checks --variant performance` passed, 49 of 49, before the last edit of the evidence script and its test. No Rust file changed after it.
- With `MARA_BIN`, 651 of 660 tests fail with a program that does nothing, and 65 fail with the published release.
- `verification-changes` and `test-changes` against 488c3240 are `unavailable`, because this change indexes two more kinds of file. A comparison of the two whole snapshots, without the line numbers, shows no lost test, link or item, and four new `verifies` links.

**Ruled out:**

- TLC 1.8.0, whose published file is rebuilt in place, so no checksum can pin it.
- Letting `dev evidence` run the two checks. `main` may differ from the release on purpose, and the model needs Java.
- `not_a_test` as a state that never fails the evidence. A misplaced marker would go unnoticed.

The port and its open questions are in mara-2h3wx1.

## Changes after the review of b3c78183

Two reviewers found eight defects, all fixed:

- `Writes.tla` marks ADR-WRITE-MODEL instead of three requirements, whose gate `tests-passed` failed on a marker without a test. The gate passes again for all three.
- `dev verify cli` gives each run its own copy of the release's project and compares what changed in it. It also compares special permission bits and output after the last MCP answer. It replaces the version only in the answers that depend on it.
- The reports of nextest, Vitest and Go name the sources of the project, so their rows have paths.
- `MARA_BIN` can be a symbolic link and can have a version of its own.
- Two wrong lines in the skills.

**Proof.** A build of Mara with the version 0.1.0 matches in all 322 cases, and started through a link it passes all 660 tests outside `hosts` and `performance`. `dev verify cli` rejects the release behind a wrapper that writes a stray file, sets a sticky bit or adds text after the last MCP answer.

A second review, of b8b5d9b6, confirmed these fixes and found three more defects, also fixed: `--version` of a candidate ran in the checkout, the mode of the project's own directory was not compared, and `verify-mara` named the wrong suite for the browser package and the Node library.
