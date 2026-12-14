---
title: Avoid browser stack overflow when Soufflé clones a deeper scan plan
status: done
type: bug
discovered_from: mara-yhv9x6
created_at: 2026-12-14T15:43:31Z
closed_at: 2026-12-14T18:08:54Z
---

After the fix for mara-yhv9x6, project validation still diverges at 1,000 numeric joins. In the browser host fixture with one accepted item, declare the following program and use bothSeverities("p.dl", "bad"). Replace the ellipsis with every consecutive hop from x0 through x1000.

```datalog
.include "mara.dl"
.decl hop(a: number, b: number)
hop(0,0).
.decl bad(m: Mid)
bad(m) :- item(m, _, _, "accepted", _, _), hop(x0, x1), ..., hop(x999, x1000), x0 = 0, x1000 = 0.
```

The CLI reports the configured error and warning. Chromium Workspace reports a program fault with “Maximum call stack size exceeded”. Both run the program once, edits survive and a subsequent two-hop validation succeeds. At 400 and 800 hops the hosts agree. A symbolized WebAssembly build shows recursive Scan, Filter and Break cloning on the stack. This is separate from the filter traversal, tuple search and Break dispatch fixed for the 800-hop cases.

- [x] Restore CLI and Chromium parity during plan copying without changing admitted syntax or resource limits. Check REQ-SAME-RESULT-ON-EVERY-HOST, REQ-PROGRAM-FAULTS-REPORTED and ADR-SOUFFLE-AS-PROCESS.

## Summary of Changes

PR #120 fixed this case in 08dd58b. On omair (`uname -m` reported `aarch64`, Node reported `arm64`), all ten Chromium cases passed after fresh native and WebAssembly builds. Run `cargo test --locked -p mara --test hosts browser_limits -- --nocapture` to repeat the check.

The numeric case leaves one accepted item and joins `hop(0, 0)` from x0 through x1000 with both endpoints fixed at zero. With `bothSeverities("p.dl", "bad")`, the CLI and Chromium returned exactly `as-error` and `as-warning`. Each host ran the program once per request. The CLI spawned one subprocess and Chromium spawned none. The exported edit was unchanged. The next validation with the standard rule matched the CLI, as did the workspace files (REQ-BROWSER-LOCAL-WORKSPACE).

## Decisions made

- Keep the implementation from #120 under ADR-SOUFFLE-AS-PROCESS. The browser walks scans iteratively and moves the child when replacing a scan, avoiding recursive copies of the remaining joins. The admitted syntax and resource limits stay unchanged.
