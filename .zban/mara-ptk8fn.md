---
title: Bound the npm tests by their work instead of the pack module
status: in-progress
type: task
discovered_from: mara-f8q0w3
created_at: 2026-12-25T23:13:46Z
---

## Goal

Shorten the last Hosts job of a full CI run, whose length the npm tests set, without losing anything that they prove.

## Context

The last Hosts job of a full run starts the npm tests in the background beside its host tests. Measured on GitHub on 2026-12-25 (ubuntu-22.04 x64, 4 vCPU), in ten reruns of a branch that splits the host tests, the host tests ended after 25 to 56 s and the npm tests after 37 to 74 s.

Vitest runs files side by side and the cases of one file one after another. `packages/mara-npm/tests/pack.test.ts` took 35.5 s of a suite of 36.9 s, and the next longest file 11.5 s, so one file bounds the suite.

Touches the tests of ADR-BUNDLED-DOCS and ADR-SCRIPT-FREE-NPM-PACKAGES. No contract changes.

## Tasks

- [ ] Audit what each case of the file leaves for the later ones
- [ ] Split the file so that no module takes much longer than the next longest file of the suite
- [ ] Show that every case runs once with the same name and body
- [ ] Measure the suite before and after
