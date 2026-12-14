---
title: Investigate the browser stack overflow on long rule bodies accepted by the CLI
status: in-progress
type: bug
discovered_from: mara-zeecxe
created_at: 2026-12-14T15:24:44Z
---

The independent review of #117 found that a Soufflé rule with 800 chained atoms overflowed the stack in Chromium while the CLI succeeded. A chain of 400 worked. Both the older WebAssembly module and the interpreter-exceptions build showed the discrepancy. This differs from nested expressions and the provenance column or literal limits. See REQ-SAME-RESULT-ON-EVERY-HOST, REQ-PROGRAM-FAULTS-REPORTED, REQ-BROWSER-LOCAL-WORKSPACE and ADR-SOUFFLE-AS-PROCESS.

- [ ] Reproduce with an admitted program through both the real CLI and Chromium Workspace. Check the ordinary evaluation outcome and work counts at 400 and 800 atoms. Identify whether the failing stack belongs to the host or to the interpreter.
- [ ] Restore parity if possible within the existing evaluation limits and supported language. Verify no edits are lost and the worker answers a subsequent valid evaluation. Preserve the output, memory, time and nesting guards. Escalate if a change to an accepted limit, admitted syntax or capability is necessary. Record evidence and decisions.
