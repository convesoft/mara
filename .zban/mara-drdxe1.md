---
title: Reject non-map arguments before the HTTP client drops their values
status: in-progress
type: bug
discovered_from: mara-v5279e
created_at: 2026-12-14T14:14:20Z
---

On d08b7f5, DaemonClient enumerates a boxed Number, boxed Boolean or Date passed as the argument map as if it were an empty object. It also drops those values in the input map position. Node and Workspace reject scalar arguments. The real three-client review confirmed the argument mismatch and boxed Number and Boolean input mismatches. JSON serializes a Date as text. Check REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

- [ ] Compare the three clients on the same calls with real Node, Chromium and the HTTP listener. Prevent dispatch with invalid-argument for boxed numbers, boxed booleans and dates used in place of argument or input maps. Keep valid maps and the documented handling of omitted properties, nulls and unavailable operations.
- [ ] Check typed refusals with and without debug stats, zero work and no listener requests or edits for rejected calls. Confirm subsequent valid calls match the CLI. Record the decision and proof.
