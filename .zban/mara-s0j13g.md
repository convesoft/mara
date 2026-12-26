---
title: Remove the browser client's check for an option kind that no tool has
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:51:03Z
---

Unit `guards:packages` of the cleanup campaign. Outcome: each of two checks in the JavaScript packages is removed if it guards a state that cannot occur, and kept with a reason otherwise. No output changes.

- `npm-01/f2`: `packages/mara-browser/daemon.js` handles an option kind `integers`. The kinds come only from the constant `TOOLS` in that file, which holds `integer`, `string`, `strings` and `inputs`. `index.js` and `parity.test.ts` import the table and only read it.
- `npm-02/f5`: `packages/mara-npm/scripts/pack.mjs` leaves out `libc` for a platform without one. Kept. Both platforms of today have `libc`, but the macOS row that mara-ag4ees plans would not, and without the check its manifest would hold `"libc": [null]`.

A reported bug sits in the edited function and keeps its behavior: the client drops a misspelled argument whose value is null (`bugs.md`, `packages/mara-browser/daemon.js:110`).

- [ ] Remove the `integers` cases from `daemon.js`
- [ ] Show that old and new client answer the same calls alike
- [ ] `checks:fast` runs as many tests as at the base
