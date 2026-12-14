---
title: JavaScript clients diverge on MaraError, debugStats, null options, and non-JSON/undefined inputs
status: done
type: bug
tags:
  - audit
parent: mara-qzp1gd
created_at: 2026-11-25T18:30:35Z
closed_at: 2026-12-14T10:38:44Z
---

From the post-`mara-xzfeyj` architecture audit at `4cbcf26` (Finding #1, wave: `seam`).

`MaraError`, `NO_WORK`, and `invalidArgument`/`refused` are duplicated across `packages/mara-npm/lib/index.js`, `packages/mara-browser/errors.js`, `index.js`, `worker.js`, and `daemon.js`, and the three JS clients disagree on four caller-visible contracts:
1. `Workspace.run` leaves `error.stats` `undefined` when `{ debugStats: true }` is passed on non-cloneable args (`index.js:78`), non-JSON args (`worker.js:173-179, 265`), or non-string `name` (`crates/mara-wasm/src/lib.rs:163, 354-364`), contrary to `docs/hosts.mara.md#node-library-and-typed-clients`.
2. `Workspace.run` (`index.js:92`) reads `options.debugStats === true` without optional chaining, throwing a raw `TypeError` when `options` is `null` (`Client` and `DaemonClient` use `options?.debugStats === true`).
3. `DaemonClient.run` (`daemon.js:218-222`) does not wrap `JSON.stringify` errors (e.g. `BigInt` or circular reference in `input`) in `MaraError("invalid-argument")`.
4. `DaemonClient.request` (`daemon.js:151-159`) rejects `{ a: undefined }` in `input` via `Object.entries`, whereas `Client` and `Workspace` serialize with `JSON.stringify` (omitting `undefined`).

- [x] Consolidate `MaraError`, `NO_WORK`, and `invalidArgument(message, stats)` into one shared module
- [x] Align all four behaviors across `Client`, `DaemonClient`, and `Workspace` with regression tests
- [x] Local checks pass

See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE, REQ-SAME-RESULT-ON-EVERY-HOST.

## Decisions made

- Treat null options and undefined input properties as omitted in JavaScript and TypeScript. Keep the existing JSON behavior for array positions.
- Reject non-string operation names, functions and symbols before execution. Coercion let an array select a real operation and JSON silently dropped a function in Node.
- Use the existing browser error module in both package entry points so one instanceof check covers all clients. Keep browser availability ahead of argument inspection.

## Summary of Changes

On b6b0cb2, Chromium omitted Workspace refusal stats and threw TypeError for null options. DaemonClient leaked TypeError for BigInt and cyclic rows and refused an undefined input. Node and DaemonClient ran an array as an operation name.

The library_parity test now checks all three clients in Node and Chromium against direct CLI results, including a successful query with the undefined input omitted. Refusals report invalid-argument and zero work with debug stats. Only two requests ran through the listener. The packed dispatcher exports the same MaraError class from both entry points.

Passed pnpm run checks:fast and berth --exclusive pnpm run checks, including library_timing and all 32 selected release performance tests. Worktree Mara project fix found nothing to change, schema and project validation reported no errors or warnings, and zban check passed. The enforcement map and enforcement-links show library_parity verifies REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.
