---
title: Share the repeated test code of the Node and browser hosts
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:40:28Z
closed_at: 2026-12-25T19:50:02Z
---

## Goal

The hosts tests of `mara`, which run the library in Node and the workspace in a browser, hold each repeated piece of test code once, and test exactly what they tested before.

Mara items: REQ-SAME-RESULT-ON-EVERY-HOST, REQ-BROWSER-LOCAL-WORKSPACE, REQ-NODE-LIBRARY, REQ-EVALUATION-TIME-LIMIT, REQ-WORK-FOLLOWS-CHANGE. None changes.

## Context

Audit units `merge--mara-tests-hosts` and `handed--merge-mara-tests-hosts`, 24 findings in `crates/mara/tests/hosts/node.rs` and the TypeScript files below `crates/mara/tests/hosts/node`. Shared code goes into the existing files of `node/support/`.

- [x] `support/hosts.ts`: the hooks of the six browser suites, the zero counters and the removal of a file with its empty directories
- [x] `support/programs.ts`: the long program, the only program fault and the check of the query, view and gate that a fault stops
- [x] `support/library.ts`: the comparison of files, the run of `tsc` and the sending of a request to a client
- [x] `support/lockstep.ts`: the exchange with `mara mcp`
- [x] `limits.test.ts`: the two repeated evaluations
- [x] `support/hosts.ts` and `node.rs`: what Node, Chromium and `Host::fixture` already do
- [x] Each Vitest case runs and passes as before
- [x] A broken check in each support file fails a named test

## Summary of Changes

23 of the 24 findings are merged, which removes 141 lines net outside `.zban/`. No Mara item changes, no `@mara` marker moves, and no limit, timeout or retry count changes.

How the copies differed:

- `toolList` read the reply of `mara mcp` without checking that it had a result. It now fails with the assertion of `mcpDirect` instead of a type error.
- The `tsc` run of the parity test did not check that the compiler started. It now makes the check of `types.test.ts` too.
- The query, view and gate checks of a fault differed only in their failure messages. All of them now name the case.
- Three of the six browser suites need Soufflé's module before any test, and `browserSuite` checks for it there. The other three still check for it in the tests that need it.
- The page's base64 helpers returned an empty text for exported contents that are no `Uint8Array`. `toBase64` fails for them.

Proof, on Linux against the base `5d494869`:

- `pnpm run checks:fast` passes. The 779 nextest cases of `mara` are the same by name and result.
- The 82 Vitest cases of the hosts suite are the same by name and result: 26 for Node and 56 for the browser.
- `verification-changes` and `test-changes` return only their `complete` row, with 1,266 tests on both sides.
- With one check broken in each shared helper, named tests failed, and the files were then restored:
  - `NO_WORK` in `hosts.ts`: "the same read request again reads, hashes, parses, builds, checks and runs nothing"
  - `removeFile` in `hosts.ts`: "a directory goes with its last file, so that a file can take its path"
  - `unchanged` in `library.ts`: "a create killed before step 2 changes nothing"
  - `typecheck` in `library.ts`: "the library's types check every operation and hold no any"
  - `onlyFault` in `programs.ts`: "a conversion fault keeps edits and the same worker evaluates the corrected field"
  - `entriesFail` in `programs.ts`: "a Soufflé module truncated is a fault without a line for each declared program"
  - `mcpResult` in `lockstep.ts`: "the browser's daemon client declares the parameters of mara mcp's tools"
- On Node 26.15.1, `closeAllConnections` ended a request without an answer, a half-sent request and a connection without a request.

Audit bugs in these files, kept as they are: `mara-tests-19/b2`, `node-host-tests-01/b3`, `node-host-tests-02/b1` to `b4`, `node-host-tests-03/b1` and `b2`, and `node-host-tests-04/b1`.

Skipped: `node-host-tests-01/f2`, which replaces `until` in `limits.test.ts` with `vi.waitUntil`. The review found that `vi.waitUntil` rejects at its deadline without a last check, so a worker that closes just before the deadline would fail a test that passes today.

Ruled out: a callback that assigns the page to a variable of each suite. It keeps the tests' lines as they are, but each suite would still declare its variables and their types.
