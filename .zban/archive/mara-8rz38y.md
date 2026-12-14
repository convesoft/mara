---
title: Keep boxed BigInt maps and Date parameters from changing meaning across clients
status: done
type: bug
discovered_from: mara-drdxe1
created_at: 2026-12-14T14:55:53Z
closed_at: 2026-12-14T15:07:26Z
---

The PR #115 review reproduced two pre-existing differences before and after ca41327. DaemonClient drops a boxed BigInt (Object(1n)) used as the argument map or a query input map. The HTTP request builder even turns project_fix with that value into a normal write request. Node and Workspace reject it. Conversely, a Date passed to search as query, get as node, or a query as inline input becomes ISO text in Node and Workspace while DaemonClient refuses it. See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

- [x] Reproduce both mismatches in real Node and Chromium with a workspace and HTTP listener. Reject these invalid arguments consistently before dispatch. Preserve valid primitive strings including ISO text, omitted or null properties and unavailable operation precedence.
- [x] Verify typed errors and zero work with debug stats, absence of stats otherwise, no HTTP requests and no writes on refusal, including project_fix in a disposable project where it would edit files. Check successful follow-up calls. Record decisions and evidence.

## Decisions made

- Check the cloned maps for boxed BigInt values before the HTTP client enumerates them. Check scalar parameters, repeated options and inline inputs for Date objects before JSON can turn them into ISO strings or null. Leave query row cells unchanged.

## Proof

On 55db900, the lean project probe showed that the HTTP client sent both boxed maps and project_fix added a missing anchor. Node and Chromium Workspace accepted dates as search text, filters and inline inputs, looked up the ISO text for get and ignored an invalid date as a cursor. The expanded parity test counted 19 listener requests instead of 13.

After the fix, the lean probe sent only two valid ISO strings to the listener. All three clients refused the 12 invalid calls without work or edits. The parity test repeated those cases with null options and with debug stats off and on. Each refusal returned MaraError with invalid-argument, zero counters when requested and no stats property otherwise. Nine valid calls matched the CLI. Four unavailable browser calls reached the listener without running.

All 10 host tests, pnpm run checks:fast and pnpm run checks passed, including 33 release performance tests. Mara found nothing to fix and reported no schema or project diagnostics. All three requirements link to library_parity.
