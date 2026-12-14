---
title: Align JavaScript client refusals for boxed limits and unpaired surrogates
status: in-progress
type: bug
discovered_from: mara-43mfwt
created_at: 2026-12-14T13:11:41Z
---

The independent review of PR #109 found two existing cases where the client transports disagree under REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST. Both occurred on 4a0dcdf and 5315964.

A boxed limit such as new Number(NaN) reaches Node and Workspace as null and drops the bound. A boxed 1 becomes 1. DaemonClient rejects both. A query row with a lone UTF-16 surrogate such as "\ud800" raises a raw error on Node, invalid-argument in Workspace and malformed-request through DaemonClient.

- [ ] Reproduce both cases on Node and in Chromium with the workspace and a real listener. Make the clients agree on typed refusals before dispatch without accepting previously rejected arguments. Preserve unavailable-operation precedence and zero work on early rejection.
- [ ] Check valid primitive limits, paired surrogates and legitimate escaped text, stats on and off, and successful calls after refusals. Record the decision and proof.
