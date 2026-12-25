---
title: Share reply and module loading in the browser package and the Node library
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:32:08Z
---

The browser package and the Node library each hold their own copy of the same steps: turning an answer into a result or a `MaraError`, fetching a WebAssembly module, placing files in a frame and declaring the type `MaraError`. This issue keeps one copy of each. Both packages behave for their users as before.

- `errors.js` takes the reply handling of `daemon.js` and `lib/index.js`, and the module fetch of `worker.js` and `souffle-worker.js`. It is already packed for both entry points, so no published file is added.
- `worker.js` builds the file list of a frame in one function.
- `operations.d.ts` declares `MaraError`. Both `index.d.ts` files export it from there.
- `packages/mara-npm/tests/support.ts` reads a request body with `node:stream/consumers`.

One of the six findings stays out. `npm-01/f8` would replace the copy in `bytes` of `packages/mara-browser/index.js` with `new Uint8Array(view)`. For a `Uint8Array` whose buffer was transferred away, V8 then reports "Cannot perform Construct on a detached or out-of-bounds ArrayBuffer" instead of "Cannot perform %TypedArray%.prototype.set on a detached or out-of-bounds ArrayBuffer". A caller of `createWorkspace` or `write` sees that message.

The two copies of the frame's file list differed in one way: the one for `ran` answers null for absent bytes. The shared one keeps that. A page's call always carries bytes, because `index.js` checks them first.

The edited code implements REQ-NODE-LIBRARY and REQ-BROWSER-LOCAL-WORKSPACE. Neither contract changes. The audit reported bugs in the edited files, among them the public constructor of `MaraError` and the dropped null arguments in `daemon.js`. They keep their behavior here.

- [ ] Apply the five remaining findings
- [ ] Show that the types, error messages and published files are unchanged, and that no test, marker or check is lost
