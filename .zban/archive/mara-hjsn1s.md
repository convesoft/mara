---
title: Share reply and module loading in the browser package and the Node library
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:32:08Z
closed_at: 2026-12-25T18:39:34Z
---

The browser package and the Node library each hold their own copy of the same steps: turning an answer into a result or a `MaraError`, fetching a WebAssembly module, placing files in a frame and declaring the type `MaraError`. This issue keeps one copy of each. Both packages behave for their users as before.

- `errors.js` takes the reply handling of `daemon.js` and `lib/index.js`, and the module fetch of `worker.js` and `souffle-worker.js`. It is already packed for both entry points, so no published file is added.
- `worker.js` builds the file list of a frame in one function.
- `operations.d.ts` declares `MaraError`. Both `index.d.ts` files export it from there.
- `packages/mara-npm/tests/support.ts` reads a request body with `node:stream/consumers`.

One of the six findings stays out. `npm-01/f8` would replace the copy in `bytes` of `packages/mara-browser/index.js` with `new Uint8Array(view)`. For a `Uint8Array` whose buffer was transferred away, V8 then reports "Cannot perform Construct on a detached or out-of-bounds ArrayBuffer" instead of "Cannot perform %TypedArray%.prototype.set on a detached or out-of-bounds ArrayBuffer". A caller of `createWorkspace` or `write` sees that message.

The two copies of the frame's file list differed in one way: the one for `ran` answers null for absent bytes. The shared one keeps that. A page's call always carries bytes, because `index.js` checks them first.

The edited code implements REQ-NODE-LIBRARY and REQ-BROWSER-LOCAL-WORKSPACE. Neither contract changes. The audit reported bugs in the edited files, among them the public constructor of `MaraError` and the dropped null arguments in `daemon.js`. They keep their behavior here.

- [x] Apply the five remaining findings
- [x] Show that the types, error messages and published files are unchanged, and that no test, marker or check is lost

## Summary of Changes

Five findings are applied in nine files, which removes 10 lines net. `errors.js` gains `unwrap` and `fetchModule`, `worker.js` gains `frameFiles`, and `operations.d.ts` declares `MaraError`.

Proof, against the base `2d7e5df8`:

- `pnpm run checks:fast` passes. The same 1,066 nextest cases and 236 Vitest cases ran before and after. In the run on the unchanged base, `library_timing` failed: an event-loop wait took 360 ms on the busy laptop, and the limit is 200 ms. It passed after the change.
- A throwaway script ran the old and the new daemon client and workers on the same faked answers: results, failures with and without stats, broken JSON, a refusal, a network error, HTTP 404, a broken module and a cut download. The output is byte-identical, error messages and properties included.
- One consumer program compiles with `tsc --strict` against the old and the new declarations of both entry points, under the `nodenext` and `bundler` resolutions. It checks the exported values of each entry point and the members of `MaraError`.
- The lists of published files in `packages.mjs` are unchanged. The pack tests build the package, compare its file list and import both entry points from the unpacked copy.
- `verification-changes` and `test-changes` return only their `complete` rows, with 1,263 tests in the source on both sides. No `@mara` marker was lost or moved.

Ruled out: `npm-01/f8`, for the changed error message above. No new test covers the null answer for absent bytes, because no page's call can reach it.

The review found that an HTTP 200 answer of JSON `null` named `work` instead of `text` in its error. `unwrap` now takes `answer.text` as its first argument, which keeps the old order of reads. The comparison script covers that answer too, and a second one does the same for the Node library on a faked addon. Both give byte-identical output for the old and new code, and `pnpm run checks:fast` passes again with the same test counts.
