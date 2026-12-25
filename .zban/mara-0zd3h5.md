---
title: Merge three repeated pieces of the browser client and the WebAssembly crate
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:37:12Z
---

## Goal

The browser package's daemon client and the WebAssembly crate hold three repeated pieces of code once. A browser workspace and a browser's daemon client behave exactly as they do today. These are the units `merge:mara-browser` and `merge:mara-wasm-src` of the slop audit.

Mara items: REQ-NODE-LIBRARY covers the daemon client, and REQ-BROWSER-LOCAL-WORKSPACE with ADR-BROWSER-EVALUATION-PASSES covers the module. None changes.

## Tasks

- [ ] `daemon.js`: `request` splits every tool name on `_`, without a special case for `search` and `get`.
- [ ] `daemon.js`: a positional argument is checked by `scalar`, as a string option is.
- [ ] `mara-wasm`: one `number` function reads a count of a JSON object, for the bytes of a file and for the counts of a run.
- [ ] Compare the old and new code of each piece on edge inputs.
- [ ] Show that a named test fails when each changed line is broken.
