---
title: Reject non-map arguments before the HTTP client drops their values
status: done
type: bug
discovered_from: mara-v5279e
created_at: 2026-12-14T14:14:20Z
closed_at: 2026-12-14T14:40:39Z
---

On d08b7f5, DaemonClient enumerates a boxed Number, boxed Boolean or Date passed as the argument map as if it were an empty object. It also drops those values in the input map position. Node and Workspace reject scalar arguments. The real three-client review confirmed the argument mismatch and boxed Number and Boolean input mismatches. JSON serializes a Date as text. Check REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE and REQ-SAME-RESULT-ON-EVERY-HOST.

- [x] Compare the three clients on the same calls with real Node, Chromium and the HTTP listener. Prevent dispatch with invalid-argument for boxed numbers, boxed booleans and dates used in place of argument or input maps. Keep valid maps and the documented handling of omitted properties, nulls and unavailable operations.
- [x] Check typed refusals with and without debug stats, zero work and no listener requests or edits for rejected calls. Confirm subsequent valid calls match the CLI. Record the decision and proof.

## Decisions made

- Check the argument map and query input map after structured cloning. Reject boxed strings, numbers, booleans and dates before enumeration or JSON serialization. This preserves null as an omitted map and prevents an invalid date from becoming null. The check leaves individual input values and row cells alone.

## Proof

On 9df9687, DaemonClient sent 24 extra requests for boxed numbers, boxed booleans and valid and invalid dates in both positions across three stats settings. Node and Chromium Workspace also ran project_fix with an invalid date.

All 10 host tests passed after the fix. Each client rejected all 30 map cases with MaraError and invalid-argument. Work counters stayed at zero with debug stats and the stats property was absent otherwise. Neither disk files nor the workspace changed. The listener received seven valid calls and three unavailable operations. Only the seven valid calls ran, and their results matched the CLI.

The fast checks and Mara schema and project validation passed. The enforcement map links all three requirements to library_parity.
