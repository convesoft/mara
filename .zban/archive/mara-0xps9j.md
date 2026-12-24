---
title: Accept flat JSON arrays for single-column query inputs
status: done
type: feature
created_at: 2026-12-23T19:05:20Z
closed_at: 2026-12-24T21:34:40Z
---

Use a JSON list of paths from Git directly with `mara query view affected-tests --input path=@changed-paths.json`.

On Mara 0.4.1-rc.2, the Increment trial failed because Mara required a list for each row. The caller had to wrap every path in its own array.

See [request inputs](../docs/rules/index.mara.md#inputs-a-request-supplies), [REQ-EXTERNAL-RECORDS-AS-SUPPLIED](../docs/rules/index.mara.md#01M7BF6HDVZSZM8E9BAEF7NNQ0) and [REQ-LEAN-CHANGE-IMPACT](../docs/project.mara.md#01MAF4NS5NNA0VVWFHBA4XG0FM).

## Acceptance

- [x] For a single-column input, accept each value in a flat JSON array as one row. Keep the existing array of rows valid.
- [x] Run the command above with `["src/a.rs","src/b.rs"]` and with `[["src/a.rs"],["src/b.rs"]]`. Use paths with known affected tests. Verify that both runs return the same expected rows.
- [x] Apply the same column checks to both forms. Require strings for symbols and signed 32-bit integers for numbers.
- [x] Reject malformed JSON, mixed flat and nested rows, wrong column counts and invalid values such as `["src/a.rs",42]` for `path`.
- [x] Keep multi-column inputs unchanged. Accept valid rows of the declared width and reject a flat list even when its length matches that width.

## Summary of Changes

- `check_rows` in `crates/mara-engine/src/facts/inputs.rs` reads each value of a flat list as one row when the input has one column. The first entry decides the form, so a mixed list is refused. Every host goes through this check.
- The MCP schema, the help of `--input`, the types in `operations.d.ts` and [request inputs](../docs/rules/index.mara.md#inputs-a-request-supplies) describe the flat form. The example for `affected-tests` uses it.
- Tests: engine cases for both column kinds and each refusal, `affected-tests` in the lean template with both forms, and a flat file through the CLI and MCP.

`affected-tests` on this repository gives the same 30 rows for both forms. `pnpm run checks:fast` exits 0. Mara items: REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-LEAN-CHANGE-IMPACT, REQ-CLI-MCP-PARITY.
