---
title: Remove the mechanical junk from the npm package
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:59:19Z
---

An audit of the repository at `11355cbd` found 17 small leftovers of coding agents in 14 files of `packages/mara-npm`: comments that repeat the code, wrong comments, unused parameters, a wrapper with one caller and wordy idioms.

Outcome: these are gone, and the package behaves and is tested exactly as before.

- [ ] Apply each finding that the code confirms
- [ ] The same tests run and pass before and after, and no `@mara` marker is lost

Out of scope:

- The guard on `platform.libc` in `scripts/pack.mjs` (finding npm-02/f5). Findings about impossible cases belong to a separate pass over guards.
- The bugs that the audit reported in the same files, among them the `run` overloads in `lib/operations.d.ts` that let a caller omit required arguments. Their behavior stays as it is.
