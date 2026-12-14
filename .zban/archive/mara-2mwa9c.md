---
title: Align JavaScript client refusals for boxed limits and unpaired surrogates
status: done
type: bug
discovered_from: mara-43mfwt
created_at: 2026-12-14T13:11:41Z
closed_at: 2026-12-14T13:34:30Z
---

The independent review of PR #109 found two existing cases where the client transports disagree under REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST. Both occurred on 4a0dcdf and 5315964.

A boxed limit such as new Number(NaN) reaches Node and Workspace as null and drops the bound. A boxed 1 becomes 1. DaemonClient rejects both. A query row with a lone UTF-16 surrogate such as "\ud800" raises a raw error on Node, invalid-argument in Workspace and malformed-request through DaemonClient.

- [x] Reproduce both cases on Node and in Chromium with the workspace and a real listener. Make the clients agree on typed refusals before dispatch without accepting previously rejected arguments. Preserve unavailable-operation precedence and zero work on early rejection.
- [x] Check valid primitive limits, paired surrogates and legitimate escaped text, stats on and off, and successful calls after refusals. Record the decision and proof.

## Decisions made

- Require finite primitive numbers and well-formed UTF-16 in argument keys and string values. Check the original members in the shared JSON replacer before JSON unboxes numbers or escapes text. This preserves literal backslashes and valid pairs.

## Proof

On bdaf0f4, Node and Chromium Workspace returned 20 items for a boxed NaN and one for a boxed 1. DaemonClient rejected both. For a lone surrogate, Node returned GenericFailure, Workspace returned invalid-argument and DaemonClient returned malformed-request.

With the change, all 10 host tests passed. The three clients rejected the same inputs with MaraError and invalid-argument, zero work with debug stats and no stats otherwise. The real listener received three successful calls and one unavailable operation. Its served count rose by three.

The host tests, pnpm run checks:fast, Mara schema and project validation, and zban check passed. The enforcement map links library_parity to all three requirements.
