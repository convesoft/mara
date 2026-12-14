---
title: souffle-worker.js leaves WebAssembly.instantiate rejections unhandled, hanging until timeout
status: done
type: bug
tags:
  - audit
parent: mara-qzp1gd
created_at: 2026-11-25T18:30:35Z
closed_at: 2026-12-14T10:06:23Z
---

From the post-`mara-xzfeyj` architecture audit at `4cbcf26` (Finding #3, wave: `behavior`).

In `packages/mara-browser/souffle-worker.js:121-124`, `instantiateWasm` runs `WebAssembly.instantiate(compiled, imports).then((created) => done(created, compiled))` with no `.catch()`. If instantiation rejects (e.g. `RangeError` OOM allocating the 32 MiB initial memory in a constrained tab), `done()` is never called, `await factory(instance)` never settles, and the parent worker waits out `run.time_limit_ms` (default 10 s) before terminating it and misreporting `limit: "time"` instead of `limit: "memory"` or `fault`. Also hoist `TextEncoder`/`TextDecoder` at lines 69 and 174 to module constants.

- [x] Handle `WebAssembly.instantiate` rejections immediately in `souffle-worker.js`, reporting `limit: "memory"` on OOM or `fault` on other instantiation errors
- [x] Hoist `TextEncoder` and `TextDecoder` to module constants
- [x] Regression test and local checks pass

## Summary of Changes

The Soufflé worker handles instantiation rejections and reuses its UTF-8 encoder and decoder. The browser limit tests cover REQ-BROWSER-LOCAL-WORKSPACE, REQ-PROGRAM-FAULTS-REPORTED and REQ-EVALUATION-TIME-LIMIT.

`cargo nextest run --locked -p mara --test hosts browser_limits` reported a 10 s time limit for both failures on 61a51d4. With the fix, all six Chromium cases passed. A simulated allocation failure reported the memory limit and missing imports produced a host fault. Both cases preserved unexported edits and the next validation succeeded.

`pnpm run checks:fast` and `berth --exclusive pnpm run checks` passed with `NEXTEST_TEST_THREADS=3`, including all 32 selected release performance tests. The first run at default concurrency failed three unrelated grammar cases tracked in mara-9m8se9. Mara found nothing to fix, schema and project validation passed, and the enforcement map showed behavioral checks for all three requirements. `zban check` passed.

## Decisions made

- Report an instantiation error immediately through the existing memory limit or host fault result. Waiting for the evaluation deadline discards the cause.
- Recognize out-of-memory messages when creating the instance. Other failures retain the browser's reason, and the next run can reuse the compiled module.
