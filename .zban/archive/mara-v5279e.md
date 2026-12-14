---
title: Align boxed string argument handling across JavaScript clients
status: done
type: bug
discovered_from: mara-2mwa9c
created_at: 2026-12-14T13:46:13Z
closed_at: 2026-12-14T14:01:06Z
---

At bdaf0f4 and 3a8921c, search with query set to new String("Goal") runs on Node and Workspace but DaemonClient rejects the argument. The public TypeScript API takes primitive strings. JSON unboxes the wrapper after the shared replacer. The HTTP client checks argument types before that conversion. See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

- [x] Reproduce the mismatch in Node and Chromium with the workspace and a real listener. Give boxed string arguments consistent typed refusals before dispatch without accepting previously rejected arguments. Preserve unavailable-operation precedence and zero work on early rejection.
- [x] Verify ordinary primitive text, Unicode, string arrays, inline input and documented query rows, debug stats on and off, and successful follow-up calls. Record the decision and proof.

## Decisions made

- Require primitive strings in operation arguments, including array elements, inline inputs and query cells. Reject a String object before JSON can unbox it. The HTTP client also checks the two maps it enumerates, since an empty boxed string has no entries.

## Proof

On 3adbcf7, Node and Chromium Workspace ran a search with a boxed query, a list with a boxed filter and a query with boxed inline text. DaemonClient rejected those calls but accepted empty boxed strings as argument and input maps. All three ran a query with a boxed cell.

All 10 host tests passed after the change. Each client rejected the six cases with MaraError and invalid-argument, zero work with debug stats and no stats otherwise. The real listener received five valid calls and two unavailable operations. Only the five valid calls increased its served count. Valid calls after the refusals matched CLI results for primitive strings, Unicode, arrays, inline text and query rows.

The fast checks, Mara schema and project validation, and zban check passed. The enforcement map links all three requirements to library_parity.
