---
title: Remove the mechanical junk from the npm package
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:59:19Z
closed_at: 2026-12-25T16:04:32Z
---

An audit of the repository at `11355cbd` found 17 small leftovers of coding agents in 14 files of `packages/mara-npm`: comments that repeat the code, wrong comments, unused parameters, a wrapper with one caller and wordy idioms.

Outcome: these are gone, and the package behaves and is tested exactly as before.

- [x] Apply each finding that the code confirms
- [x] The same tests run and pass before and after, and no `@mara` marker is lost

Out of scope:

- The guard on `platform.libc` in `scripts/pack.mjs` (finding npm-02/f5). Findings about impossible cases belong to a separate pass over guards.
- The bugs that the audit reported in the same files, among them the `run` overloads in `lib/operations.d.ts` that let a caller omit required arguments. Their behavior stays as it is.

## Summary of Changes

16 of the 17 findings are applied. The package loses 26 lines net. No Mara item changes.

Proof, on Linux arm64 against the base `003f3f8a`:

- `pnpm run checks:fast` passed before and after. Each result covers 1,066 nextest and 214 Vitest cases, and the Vitest cases have the same names. The second run took the 225 cases of the unchanged engine crate from the Nx cache.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,252 tests on both sides. No `@mara` marker was lost.
- The old and the new `bin/mara.cjs` print the same message and exit with 1 when the native package is missing and when its binary cannot start.

`verify-install` was not run. Its test file loses only a comment.

Ruled out:

- Changing "once per process" in `docs/hosts.mara.md`. The audit calls that optional. The comment in `lib/index.js` now says that each thread keeps its own addon or error.
- Dropping the blank at the end of the description `"test "` in `tests/support.ts`. The finding keeps the default as it was.
