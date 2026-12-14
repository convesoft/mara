---
title: Align non-finite limits and custom JSON conversion across JavaScript clients
status: in-progress
type: bug
discovered_from: mara-w7amcb
created_at: 2026-12-14T10:46:09Z
---

Node, Workspace and DaemonClient should agree on non-JSON arguments under REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

The review of PR #102 reproduced both differences on the base and head. For item_list with limit set to NaN or either infinity, Node and Workspace serialize the limit as null and omit it. DaemonClient rejects the limit before dispatch. For a query input row containing an object with its own enumerable toJSON method that returns a string, Node and DaemonClient use the string. Workspace cannot clone the method.

- [ ] Reproduce both cases on all three real clients and align how they handle the arguments. Preserve the existing refusal of uncloneable arguments, zero work on early rejection and the order of unavailable-operation checks.
- [ ] Document the decision and cover it in library_parity with debug stats on and off.
- [ ] Run the local checks.
