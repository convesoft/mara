---
title: Align boxed string argument handling across JavaScript clients
status: in-progress
type: bug
discovered_from: mara-2mwa9c
created_at: 2026-12-14T13:46:13Z
---

At bdaf0f4 and 3a8921c, search with query set to new String("Goal") runs on Node and Workspace but DaemonClient rejects the argument. The public TypeScript API takes primitive strings. JSON unboxes the wrapper after the shared replacer. The HTTP client checks argument types before that conversion. See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

- [ ] Reproduce the mismatch in Node and Chromium with the workspace and a real listener. Give boxed string arguments consistent typed refusals before dispatch without accepting previously rejected arguments. Preserve unavailable-operation precedence and zero work on early rejection.
- [ ] Verify ordinary primitive text, Unicode, string arrays, inline input and documented query rows, debug stats on and off, and successful follow-up calls. Record the decision and proof.
