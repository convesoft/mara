---
title: Accept flat JSON arrays for single-column query inputs
status: todo
type: feature
created_at: 2026-12-23T19:05:20Z
---

Use a JSON list of paths from Git directly with `mara query view affected-tests --input path=@changed-paths.json`.

On Mara 0.4.1-rc.2, the Increment trial failed because Mara required a list for each row. The caller had to wrap every path in its own array.

See [request inputs](../docs/rules/index.mara.md#inputs-a-request-supplies), [REQ-EXTERNAL-RECORDS-AS-SUPPLIED](../docs/rules/index.mara.md#01M7BF6HDVZSZM8E9BAEF7NNQ0) and [REQ-LEAN-CHANGE-IMPACT](../docs/project.mara.md#01MAF4NS5NNA0VVWFHBA4XG0FM).

## Acceptance

- [ ] For a single-column input, accept each value in a flat JSON array as one row. Keep the existing array of rows valid.
- [ ] Run the command above with `["src/a.rs","src/b.rs"]` and with `[["src/a.rs"],["src/b.rs"]]`. Use paths with known affected tests. Verify that both runs return the same expected rows.
- [ ] Apply the same column checks to both forms. Require strings for symbols and signed 32-bit integers for numbers.
- [ ] Reject malformed JSON, mixed flat and nested rows, wrong column counts and invalid values such as `["src/a.rs",42]` for `path`.
- [ ] Keep multi-column inputs unchanged. Accept valid rows of the declared width and reject a flat list even when its length matches that width.
