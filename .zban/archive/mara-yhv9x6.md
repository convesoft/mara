---
title: Investigate the browser stack overflow on long rule bodies accepted by the CLI
status: done
type: bug
discovered_from: mara-zeecxe
created_at: 2026-12-14T15:24:44Z
closed_at: 2026-12-14T15:44:12Z
---

The independent review of #117 found that a Soufflé rule with 800 chained atoms overflowed the stack in Chromium while the CLI succeeded. A chain of 400 worked. Both the older WebAssembly module and the interpreter-exceptions build showed the discrepancy. This differs from nested expressions and the provenance column or literal limits. See REQ-SAME-RESULT-ON-EVERY-HOST, REQ-PROGRAM-FAULTS-REPORTED, REQ-BROWSER-LOCAL-WORKSPACE and ADR-SOUFFLE-AS-PROCESS.

- [x] Reproduce with an admitted program through both the real CLI and Chromium Workspace. Check the ordinary evaluation outcome and work counts at 400 and 800 atoms. Identify whether the failing stack belongs to the host or to the interpreter.
- [x] Restore parity if possible within the existing evaluation limits and supported language. Verify no edits are lost and the worker answers a subsequent valid evaluation. Preserve the output, memory, time and nesting guards. Escalate if a change to an accepted limit, admitted syntax or capability is necessary. Record evidence and decisions.

## Summary of Changes

On 2b45f75, ordinary CLI and Chromium Workspace queries agreed at 400 hops. At 800 hops the CLI returned the matching rows or an empty result. Chromium overflowed for both outcomes, whether the projected item belonged to the chain or came from a separate atom. A symbolized build trapped in Soufflé's recursive filter expansion with just 109,664 of 8,388,608 bytes of linear stack in use. Subsequent traces exposed filter hoisting, tuple lookups and, for disconnected joins, interpreter Break dispatch on the WebAssembly call stack.

With a fresh module, browser_limits compares the CLI and Chromium rows at 400 and 800 hops, including both outcomes at 800. Each request runs the program once, with one native spawn and zero browser spawns. Exports retain the edits and the same worker answers the next query. A two-tuple scan reaches a bad conversion only if the first tuple misses. After correcting that tuple both hosts stop before the bad conversion and return both rows.

ARM CI job 151782474664 on 244b0248 still reported a stack overflow for the disconnected match. On x86-64 the 800-hop cases passed, but Chromium reported a program fault for the 1,000-hop numeric join in mara-4znxp1. Moving the child operations alone left a recursive walk in duplicate elimination. Soufflé’s pass log stopped after the preceding filter collapse.

With both changes and a clean WebAssembly build, all ten browser_limits cases and pnpm run checks:fast passed on x86-64. The numeric join now returns the same error and warning as the CLI in one program run per request. The edit survives and the next validation agrees with the CLI.

After a fresh `pnpm nx run mara-browser:build --skip-nx-cache`, all ten cases passed in three consecutive runs of `cargo test --locked -p mara --test hosts browser_limits -- --nocapture` in Chromium on omair (aarch64). The CLI and browser agreed on connected and disconnected joins at 400 and 800 hops. At 1,000 hops the disconnected query returned both rows and numeric validation reported both diagnostics. Each host ran the program once, with one native spawn and no browser spawns. The edits survived, the worker answered the next query, and a successful lookup stopped before the bad conversion.

## Decisions made

- Walk nested filters and tuple references iteratively in the browser build. Preserve condition order and leave memory, output, nesting and time limits unchanged (ADR-SOUFFLE-AS-PROCESS).
- Dispatch the child of a false Break in the current frame. A true Break still returns to its enclosing scan. Without this change the disconnected 800-hop query still overflowed.
- Walk operations from the outermost scan inward when indexing scans and removing duplicate conditions. Move the child only when replacing its parent. Copying it at each scan recursively traversed the remaining joins (ADR-SOUFFLE-AS-PROCESS).
- Use the same iterative walk when converting scans to existence checks. With two accepted items the 1,000-hop disconnected query still failed in IfExistsConversion after indexing and duplicate removal were fixed. After this change the browser matched both CLI rows and the same worker handled the next request.
- Use the iterative walk for index scan conversion, filter collapse, condition reordering, and tuple renumbering. Recurse only within local expressions so a long join list does not deepen the walk (ADR-SOUFFLE-AS-PROCESS).
- Collect index bounds and `Break` conditions in scan order, then build the interpreter nodes from the inside out. This preserves tuple order and early exit without a recursive call per join (ADR-SOUFFLE-AS-PROCESS).
