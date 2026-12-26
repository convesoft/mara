---
title: No test covers how a browser evaluation reads the counts and the length of Soufflé's replies
status: todo
type: task
tags:
  - slop-audit
related:
  - mara-0zd3h5
created_at: 2026-12-26T11:29:31Z
---

Four checks between the browser package and the WebAssembly module can be broken without any test failing. A mistake there could show a cut-off explanation as whole, or report a wrong reason.

There is no command that shows it. Each was found by breaking the line and running the `hosts` suite, which passed. The lines at `ac3da879`:

- `stdout_length` ignored, or always the largest number (`crates/mara-wasm/src/lib.rs:298`). The module uses it to see that Soufflé's replies passed the bound of 16 MiB, `REPLY_BYTES`. It is the only sign, because the page hands over at most that many bytes (`replay` in `crates/mara/src/rules/browser.rs:343-374`).
- `stderr_at_stdout` ignored, or always 0 (`crates/mara-wasm/src/lib.rs:299`).
- A number past 32 bits read as absent (`number`, `crates/mara-wasm/src/lib.rs:254-257`).
- The string check of a positional argument removed (`packages/mara-browser/daemon.js:116`).

See REQ-BROWSER-LOCAL-WORKSPACE and REQ-NODE-LIBRARY in [hosts](../docs/hosts.mara.md), and REQ-EXPLAIN-OUTCOMES in [evaluation](../docs/rules/evaluation.mara.md).

Checked: the breaks were made for mara-0zd3h5 and not repeated here. At `ac3da879` the lines are the same, and the only unit test in `rules/browser.rs` is about how many rounds a run keeps.

- [ ] A native unit test shows that `replay` reports the overflow from `stdout_length` alone, with `stdout` no longer than the bound
- [ ] A test through `supplied` in `crates/mara-wasm/src/lib.rs`, or through a browser, fails when `stdout_length` is ignored or always the largest number. The unit test of `replay` does not reach that line
- [ ] A test fails for each of the other three breaks, or the check is removed because it cannot matter
- [ ] The breaks and the tests that fail are listed here
