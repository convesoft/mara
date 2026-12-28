---
title: Prepare the checks that a port of Mara to Blood must pass
status: in-progress
type: task
priority: high
tags:
  - blood
  - verification
created_at: 2026-12-28T13:23:57Z
---

**Outcome.** Another implementation of `mara` can be held to the checks of the Rust one before any of it is written.

The maintainer plans a port to Blood and asked for its foundation first. The port itself is not part of this issue. Until now the suites could start only the `mara` of the build, and nothing compared an executable with a published release.

Mara items: ADR-PORT-CHECKS, ADR-WRITE-MODEL.

- [ ] Run the suites that start `mara`, except `hosts`, against the executable that `MARA_BIN` names.
- [ ] Compare an executable with the published 0.4.1-rc.5 through `dev verify cli`.
- [ ] Check the order of the write procedure with TLA+ through `dev verify writes`, with each rule removed once.
- [ ] Add the skills `verify-mara` and `verify-writes`, and point to them from `AGENTS.md`.
- [ ] Compare the verification links and tests with the base commit, and find no loss.
- [ ] Pass `dev checks --variant performance` and `dev evidence`.
