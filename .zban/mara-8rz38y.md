---
title: Keep boxed BigInt maps and Date parameters from changing meaning across clients
status: in-progress
type: bug
discovered_from: mara-drdxe1
created_at: 2026-12-14T14:55:53Z
---

The PR #115 review reproduced two pre-existing differences before and after ca41327. DaemonClient drops a boxed BigInt (Object(1n)) used as the argument map or a query input map. The HTTP request builder even turns project_fix with that value into a normal write request. Node and Workspace reject it. Conversely, a Date passed to search as query, get as node, or a query as inline input becomes ISO text in Node and Workspace while DaemonClient refuses it. See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

- [ ] Reproduce both mismatches in real Node and Chromium with a workspace and HTTP listener. Reject these invalid arguments consistently before dispatch. Preserve valid primitive strings including ISO text, omitted or null properties and unavailable operation precedence.
- [ ] Verify typed errors and zero work with debug stats, absence of stats otherwise, no HTTP requests and no writes on refusal, including project_fix in a disposable project where it would edit files. Check successful follow-up calls. Record decisions and evidence.
