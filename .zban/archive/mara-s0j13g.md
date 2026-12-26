---
title: Remove the browser client's check for an option kind that no tool has
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:51:03Z
closed_at: 2026-12-26T09:52:40Z
---

Unit `guards:packages` of the cleanup campaign. Outcome: each of two checks in the JavaScript packages is removed if it guards a state that cannot occur, and kept with a reason otherwise. No output changes.

- `npm-01/f2`: `packages/mara-browser/daemon.js` handles an option kind `integers`. The kinds come only from the constant `TOOLS` in that file, which holds `integer`, `string`, `strings` and `inputs`. `index.js` and `parity.test.ts` import the table and only read it.
- `npm-02/f5`: `packages/mara-npm/scripts/pack.mjs` leaves out `libc` for a platform without one. Kept. Both platforms of today have `libc`, but the macOS row that mara-ag4ees plans would not, and without the check its manifest would hold `"libc": [null]`.

A reported bug sits in the edited function and keeps its behavior: the client drops a misspelled argument whose value is null (`bugs.md`, `packages/mara-browser/daemon.js:110`).

- [x] Remove the `integers` cases from `daemon.js`
- [x] Show that old and new client answer the same calls alike
- [x] `checks:fast` runs as many tests as at the base

## Summary of Changes

- `npm-01/f2` applied: `packages/mara-browser/daemon.js` no longer handles an option kind `integers`, in its comment, in `scalar` and in `request`.
- `npm-02/f5` skipped. The check is what keeps a platform row without `libc` working: it leaves the member out, and without it `JSON.stringify` writes `"libc": [null]`. mara-ag4ees plans such a row, so the state is planned and not impossible. The dispatcher `bin/mara.cjs` also reads `libc` as optional.

## Proof

- One writer: `git grep -nwE 'TOOLS|tools' -- packages crates/mara/tests/hosts/node/library/parity.test.ts` and `git grep -nw integers -- packages crates/mara/tests/hosts`. The table is a constant of `daemon.js`. `index.js` reads `inProcess` from it and `parity.test.ts` compares it. The `exports` of the package do not reach it. Its kinds are `integer`, `string`, `strings` and `inputs`.
- The client of `main` and the new one were run on 6,700 calls: every parameter of every operation with 25 values, with and without `debugStats`. Request bodies, results, error names, messages and codes are equal.
- `pnpm run checks:fast` passes with 1,095 nextest and 253 Vitest cases, the same cases and results as at the base.
- `verification-changes` and `test-changes` are complete with no loss, and no marker is lost.

If `mara mcp` ever offers a repeatable integer option, `parity.test.ts` fails until `TOOLS` names a kind for it, and the client then needs a case for that kind. No issue or decision plans one.
