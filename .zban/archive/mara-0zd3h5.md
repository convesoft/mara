---
title: Merge three repeated pieces of the browser client and the WebAssembly crate
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:37:12Z
closed_at: 2026-12-25T21:17:36Z
---

## Goal

The browser package's daemon client and the WebAssembly crate hold three repeated pieces of code once. A browser workspace and a browser's daemon client behave exactly as they do today. These are the units `merge:mara-browser` and `merge:mara-wasm-src` of the slop audit.

Mara items: REQ-NODE-LIBRARY covers the daemon client, and REQ-BROWSER-LOCAL-WORKSPACE with ADR-BROWSER-EVALUATION-PASSES covers the module. None changes.

## Tasks

- [x] `daemon.js`: `request` splits every tool name on `_`, without a special case for `search` and `get`.
- [x] `daemon.js`: a positional argument is checked by `scalar`, as a string option is.
- [x] `mara-wasm`: one `number` function reads a count of a JSON object, for the bytes of a file and for the counts of a run.
- [x] Compare the old and new code of each piece on edge inputs.
- [x] Show that a named test fails when each changed line is broken.

## Why the code behaves the same

- **Tool names.** For each of the 24 names in `TOOLS`, the split gives the array that the old expression gave.
- **Positional arguments.** 31,180 calls of the old and the new `request` give equal requests, or equal codes, messages, replies and work counters. The calls cover every tool and parameter with 26 values, with and without debug stats. 7,124 of them are refused with "is a string".
- **Numbers past 32 bits.** The two old functions differed. For the bytes of a file, such a number was absent. For the counts of a run, it was `usize::MAX`. The shared function gives `usize::MAX`. The range check of a file's bytes refuses that value with the message it gives for an absent number, because no frame is that long. A comparison of 1,176 pairs with 32-bit numbers found no difference.
- **Negative and missing numbers.** `as_u64` gives none for both, before and after, so each caller keeps its refusal or its default.

## Known bug left as it is

The daemon client skips a `null` argument before it checks the argument's name for unpaired surrogates (audit finding `npm-01/b1`). The skipped check is beside the edited lines.

## Summary of Changes

All three findings are applied, which removes 5 lines net.

- `pnpm run checks:fast`, `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass. The same 1,070 nextest cases ran before and after, and 248 Vitest cases ran after.
- `pnpm nx run mara:test --test hosts` ran the same 10 tests and 82 Vitest cases by name before and after.
- `verification-changes` and `test-changes` against commit 764ce4ff report no lost test, check or marker.
- "DaemonClient handles JavaScript arguments and options" fails when the split is broken, and when a positional argument is checked as an integer.
- `browser_corpus_programs`, `browser_limits`, `browser_programs` and `browser_unavailable` fail when the length of a file's bytes is not read.

Gaps in the tests, which were there before. The hosts suite passes when:

- a positional argument is not checked at all, because its boxed strings and dates are refused earlier
- `stdout_length` is ignored or always `usize::MAX`
- `stderr_at_stdout` is ignored or always 0
- a number past 32 bits counts as absent

Ruled out: treating a number past 32 bits as absent in the shared function, because an overflow of Soufflé's replies would no longer show.

## Correction

- The ticked task "Show that a named test fails when each changed line is broken" says too much. For four breaks no test fails: the ones listed under "Gaps in the tests". mara-g6csxr tracks them.
- The first of those gaps misplaces the refusal of a boxed string. In `packages/mara-browser/errors.js`, only a date is refused before the check of a positional argument, by `cloneArgs`. A boxed string passes `cloneArgs`. Without the check, `stringify` refuses it later, when the request is written.
