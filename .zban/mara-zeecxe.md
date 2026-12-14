---
title: Preserve the to_number runtime fault and rule location in the browser
status: in-progress
type: bug
discovered_from: mara-xbhcbj
created_at: 2026-12-14T13:23:13Z
---

For the same field value "abc", native validation reports a to_number failure at the rule and Chromium reports Aborted() at the programs declaration. The review of PR #110 found this on the existing runtime fault path. See crates/mara/tests/programs/faults.rs and the browser programs and limits tests.

- [ ] Compare the actual native and WebAssembly diagnostics under REQ-PROGRAM-FAULTS-REPORTED and REQ-SAME-RESULT-ON-EVERY-HOST. Preserve the actionable native fault and its location across hosts without guessing at a location or losing unrelated errors.
- [ ] Verify the real CLI and Chromium on invalid input and a successful follow-up. Keep the outcome unavailable on fault, retain edits and worker recovery under REQ-BROWSER-LOCAL-WORKSPACE, and check work counters.
