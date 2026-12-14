---
title: Browser HTTP listener validates via CLI client::args (leaking format and unvalidated supplied) and duplicates browser-unavailable lists
status: done
type: bug
tags:
  - audit
parent: mara-qzp1gd
related:
  - mara-fwy8zs
created_at: 2026-11-25T18:30:35Z
closed_at: 2026-12-14T10:09:09Z
---

From the post-`mara-xzfeyj` architecture audit at `4cbcf26` (finding 2). The browser validation fix stands independently of the archived table refactor in mara-fwy8zs.

1. `crates/mara/src/cli/daemon/server/http.rs:448-459` rejects only `project` and `input`, then delegates to `cli/client.rs:459-502` (`client::args`), which chains `[PROJECT, FORMAT]` before `operation.options`. So a browser HTTP request with `options: [["format", "human"]]` is silently accepted even though `docs/daemon.mara.md#browser-protocol` exposes no `format` option.
2. `client::args` (`client.rs:489-500`) never checks whether `operation.options` declares `Kind::Inputs` — silently accepting and ignoring `supplied` on operations without inputs — and checks `!rows.is_null()` instead of `rows.is_array()` (diverging from `tool.rs:202` and `docs/daemon.mara.md#browser-protocol`).
3. `tool::call` (`cli/tool.rs:120-146`) and `Workspace::outcome` (`cli/workspace.rs:147-165`) duplicate `(name, &Value)` lookup, `Null`/`Object` validation, and single-project `project`-parameter rejection.
4. Browser-unavailable / in-process operation lists are duplicated in four places: `client.rs:42, 432`, `workspace.rs:30`, `packages/mara-browser/daemon.js:61`, and `parity.test.mjs:62`.

- [x] Add capability flags directly on `Operation` in `crates/mara/src/cli.rs` (native + wasm32) so availability is derived from one table
- [x] Separate CLI-global options (`PROJECT`, `FORMAT`) from operation-level validation in `client::args` (or validate HTTP requests through `cli/tool.rs`), reject non-empty `supplied` on operations without `Kind::Inputs`, require `rows.is_array()`, and extract a shared bound-project helper in `cli/tool.rs`
- [x] Regression tests and local checks pass

See REQ-BROWSER-ACCESS-AUTHORIZED, REQ-SAME-RESULT-ON-EVERY-HOST.

## Decisions made

- Mark native-only document operations with `Run::InProcess` in the Rust operation table so CLI dispatch, HTTP and WebAssembly agree while MCP keeps both tools. Keep the equivalent flag on each affected tool in the standalone browser client. Check every flag against a real WebAssembly workspace in Chromium.
- Carry the project and output format only in their existing request fields. Require exact option and input pairs. Accept a nonempty supplied list only for operations with inputs, each with a single inline string or rows array. Return unavailable before validating operation arguments.

## Summary of Changes

The HTTP listener and native decoder check operation options against their declarations. Node and WebAssembly share lookup and argument validation for clients bound to one project. The browser protocol documents the accepted input shapes.

## Verification

- With the new listener tests on base `61a51d4`, format, undeclared inputs, string and object rows, and overlong pairs returned HTTP 200. The fixed listener returns HTTP 400 with `malformed-request`, leaves files and the served count unchanged and opens no session.
- On both builds, valid inline and row inputs matched direct CLI results. Unavailable operations returned `unavailable-operation` with zero work. The final tests also compare valid and malformed calls to unavailable operations.
- `pnpm run checks:fast` and `berth --exclusive pnpm run checks` passed, including browser parity, work counters, wasm32 and all 32 selected release performance tests. Both used `NX_DAEMON=false NX_USE_LOCAL=true`.
- Worktree Mara found nothing to fix. Schema and project validation reported no errors or warnings. The enforcement map and links show behavioral proof for all affected requirements.
