---
title: Preserve the to_number runtime fault and rule location in the browser
status: done
type: bug
discovered_from: mara-xbhcbj
created_at: 2026-12-14T13:23:13Z
closed_at: 2026-12-14T14:47:57Z
---

For the same field value "abc", native validation reports a to_number failure at the rule and Chromium reports Aborted() at the programs declaration. The review of PR #110 found this on the existing runtime fault path. See crates/mara/tests/programs/faults.rs and the browser programs and limits tests.

- [x] Compare the actual native and WebAssembly diagnostics under REQ-PROGRAM-FAULTS-REPORTED and REQ-SAME-RESULT-ON-EVERY-HOST. Preserve the actionable native fault and its location across hosts without guessing at a location or losing unrelated errors.
- [x] Verify the real CLI and Chromium on invalid input and a successful follow-up. Keep the outcome unavailable on fault, retain edits and worker recovery under REQ-BROWSER-LOCAL-WORKSPACE, and check work counters.

## Summary of changes

Soufflé now reports the failed conversion and its active rule in Chromium. The WebAssembly smoke test rejects cached modules that lose this diagnostic.

## Verification

At 82254f8 the CLI reported `to_number("abc")` at .mara/rules/p.dl:3 and Chromium reported `Aborted()` at .mara/config.toml:9. Both now give the same diagnostic, including the rule span. The two-rule case identifies line 4. Queries and views fail, and gates and reports stay unavailable. Both hosts run the program once, with one native subprocess and none in Chromium. Editing the field to 0 validates successfully in the same worker with prior edits intact.

Seven focused tests, all 27 tasks in `pnpm run checks:fast` and the full `pnpm run checks` passed, including all 33 selected performance tests. Schema and project validation reported no errors or warnings. The enforcement map has behavioral proof for all four requirements.

## Decisions made

- Enable `-fexceptions` for Soufflé's interpreter/Engine.cpp and link the exception runtime. Enabling catches across the compiler caused a wide provenance query to time out. Native WebAssembly exceptions broke the output guard.
- Use Soufflé's own diagnostic. On a generic abort the worker has neither the value nor the executing rule.
