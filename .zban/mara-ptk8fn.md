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

- [x] Audit what each case of the file leaves for the later ones
- [x] Split the file so that no module takes much longer than the next longest file of the suite
- [x] Show that every case runs once with the same name and body
- [x] Measure the suite before and after

## Results

`pack.test.ts` is now four modules and `pack-support.ts`. All 253 cases have the names they had on `main`, and every case has the same body. No case left state for a later one: each makes its own workspace, and each of the 25 passes alone.

Vitest's `Duration`, on one machine:

| Conditions | Before | After |
| --- | --- | --- |
| 32 threads, Nx target, median of five alternating runs | 11.3 s | 6.5 s |
| Four pinned logical CPUs, three workers and no Vitest cache, as on CI, median of three | 14.2 s | 14.7 s |

So the file no longer bounds the suite where cores are free, but four CPUs show no gain. There the suite needs about 42 s of CPU time. The CI logs agree: in three Hosts jobs the durations of all npm files add up to 132 to 188 s, which three workers cannot finish before 44 to 63 s. Those jobs took 48 to 68 s.

`pack-verify` stays the longest module. Its longest case runs the install verification twice and cannot be divided without changing its body.

## Ruled out

- Running the cases of the modules, or of the unsplit file, with `test.concurrent`: no reliable gain in three rounds on four CPUs.
- Relying on the split alone on CI. Without a cache Vitest starts the largest files first, so the short, slow modules start late. Starting the longest first took 13.0 to 13.5 s on four CPUs. That needs a sequencer in `vitest.config.ts`, which this change leaves alone.

## Proof

`pnpm run checks:fast` passed: every target of the 10 projects succeeded, with no cache hits. The issue stays open until the paired benchmark of full CI runs shows whether the Hosts job gets shorter.
