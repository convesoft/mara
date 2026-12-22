---
title: Move the npm package tests to Vitest and TypeScript
status: done
type: task
parent: mara-nz4zdy
created_at: 2026-12-22T18:11:41Z
closed_at: 2026-12-22T18:24:55Z
---

The 13 test files in `packages/mara-npm/tests` and their helper run with Vitest and are TypeScript. The scripts they test stay as they are.

- [x] Record the choice of Vitest and TypeScript as a decision in `docs/`, with `node:test` as the rejected alternative
- [x] Pin Vitest and point the `mara-npm:test` target at it. Keep the target's inputs and its uncached policy
- [x] Convert the files. Every test that runs today still runs, with its assertions unchanged. `node:assert` can stay
- [x] Check the types with `tsc --noEmit` as part of `pnpm run checks`
- [x] Compare the test names before and after, and break one tested script to see its test fail
- [x] Update the CI path selection and any document that names `node --test` for these tests

## Summary of Changes

- `mara-npm:test` runs `vitest run` with Vitest 5.1.2. The 14 test files (the issue counted 13) and the helper `support.ts` are TypeScript.
- The new `mara-npm:typecheck` target runs `tsc --noEmit`. `pnpm run checks`, `checks:fast` and the Release job in CI run it.
- ADR-VITEST-TYPESCRIPT records the choice.

Checks: the four commands of `pnpm run checks` passed. The first three ran side by side, then the performance test ran alone. The 143 test names before and after are the same. Breaking `release-dist-tags.sh` and `packages.mjs` in a copy failed four tests. A type error failed the type check, and a run without a matching file failed.

`integration-scope.sh` needs no change, because it already selects everything under `packages/mara-npm/`. No document named `node --test` for these tests.

## Decisions made

- Vitest has no time limit for these tests, as `node --test` had none. They wait for npm, Cargo, Git and Nx.
- The tested scripts stay JavaScript, and TypeScript infers their types.
- The type check has a target of its own, so Nx caches it. The tests stay uncached.
