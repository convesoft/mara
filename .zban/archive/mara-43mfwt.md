---
title: Align non-finite limits and custom JSON conversion across JavaScript clients
status: done
type: bug
discovered_from: mara-w7amcb
created_at: 2026-12-14T10:46:09Z
closed_at: 2026-12-14T12:58:40Z
---

Node, Workspace and DaemonClient should agree on non-JSON arguments under REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

The review of PR #102 reproduced both differences on the base and head. For item_list with limit set to NaN or either infinity, Node and Workspace serialize the limit as null and omit it. DaemonClient rejects the limit before dispatch. For a query input row containing an object with its own enumerable toJSON method that returns a string, Node and DaemonClient use the string. Workspace cannot clone the method.

- [x] Reproduce both cases on all three real clients and align how they handle the arguments. Preserve the existing refusal of uncloneable arguments, zero work on early rejection and the order of unavailable-operation checks.
- [x] Document the decision and cover it in library_parity with debug stats on and off.
- [x] Run the local checks.

## Decisions made

- Reject non-finite numbers before JSON turns them into null. A null limit omits the caller's bound.
- Match the workspace's structured clone in Node and DaemonClient. This rejects an own enumerable toJSON method before it can replace a row value. A JSON replacer alone sees the replacement too late.

## Summary of Changes

On 4a0dcdf, Node and Chromium Workspace ran item_list with NaN and both infinities. Node and DaemonClient called toJSON and ran the query. The HTTP listener served five calls with debug stats on and off, including two converted rows.

The library_parity test now checks invalid-argument, zero work with debug stats and absent stats without them. The real listener serves only three valid calls. Both browser clients still report unavailable-operation before inspecting arguments. Valid rows, null options and omitted properties match direct CLI results.

Passed pnpm run checks:fast and berth --exclusive pnpm run checks, including library_parity, library_timing, packed ESM imports and all 33 selected release performance tests. Mara project fix found nothing to change. Schema and project validation reported zero errors and warnings. The enforcement map and enforcement-links show library_parity verifies REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST. zban check passed.
