---
title: Share the repeated test code of the Node and browser hosts
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:40:28Z
---

## Goal

The hosts tests of `mara`, which run the library in Node and the workspace in a browser, hold each repeated piece of test code once, and test exactly what they tested before.

Mara items: REQ-SAME-RESULT-ON-EVERY-HOST, REQ-BROWSER-LOCAL-WORKSPACE, REQ-NODE-LIBRARY, REQ-EVALUATION-TIME-LIMIT, REQ-WORK-FOLLOWS-CHANGE. None changes.

## Context

Audit units `merge--mara-tests-hosts` and `handed--merge-mara-tests-hosts`, 24 findings in `crates/mara/tests/hosts/node.rs` and the TypeScript files below `crates/mara/tests/hosts/node`. Shared code goes into the existing files of `node/support/`.

- [ ] `support/hosts.ts`: the hooks of the six browser suites, the zero counters and the removal of a file with its empty directories
- [ ] `support/programs.ts`: the long program, the only program fault and the check of the query, view and gate that a fault stops
- [ ] `support/library.ts`: the comparison of files, the run of `tsc` and the sending of a request to a client
- [ ] `support/lockstep.ts`: the exchange with `mara mcp`
- [ ] `limits.test.ts`: the two repeated evaluations, and Vitest's own wait
- [ ] `support/hosts.ts` and `node.rs`: what Node, Chromium and `Host::fixture` already do
- [ ] Each Vitest case runs and passes as before
- [ ] A broken check in each support file fails a named test
