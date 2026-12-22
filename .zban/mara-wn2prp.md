---
title: Move the npm package tests to Vitest and TypeScript
status: in-progress
type: task
parent: mara-nz4zdy
created_at: 2026-12-22T18:11:41Z
---

The 13 test files in `packages/mara-npm/tests` and their helper run with Vitest and are TypeScript. The scripts they test stay as they are.

- [ ] Record the choice of Vitest and TypeScript as a decision in `docs/`, with `node:test` as the rejected alternative
- [ ] Pin Vitest and point the `mara-npm:test` target at it. Keep the target's inputs and its uncached policy
- [ ] Convert the files. Every test that runs today still runs, with its assertions unchanged. `node:assert` can stay
- [ ] Check the types with `tsc --noEmit` as part of `pnpm run checks`
- [ ] Compare the test names before and after, and break one tested script to see its test fail
- [ ] Update the CI path selection and any document that names `node --test` for these tests
