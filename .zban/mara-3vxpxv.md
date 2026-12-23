---
title: Compute the verification scan hash in Mara
status: in-progress
type: feature
created_at: 2026-12-23T19:49:42Z
---

Compare two revisions of a lean project without asking callers to compute or pass `snapshot_scan`.

Each caller has to guess which inputs affect discovery. Two callers can give the same scan different labels. In the Increment trial on Mara 0.4.1-rc.2, both views reported `complete` when the schema or rules changed but `config.toml` stayed the same.

The document snapshot cache key includes document content. Reusing it would make a document edit look like a scan change.

See [REQ-LEAN-VERIFICATION-SNAPSHOT](../docs/comparison.mara.md#01MAFNKRYEY7TDZ1P74XDVT3JE), [REQ-LEAN-VERIFICATION-CHANGES](../docs/comparison.mara.md#01MAFNKRYENKY82N9BTQ5A7054), [REQ-LEAN-TEST-CHANGES](../docs/comparison.mara.md#01MAGVTV2Q27G6K5JC1CFTWJWH) and [REQ-LEAN-COMPARISON-UNAVAILABLE](../docs/comparison.mara.md#01MAFNKRYEVJZ9TZRXCX8EMCKQ).

## Acceptance

- [ ] Compute the hash in the engine and expose it to Soufflé. Include the engine version relevant to discovery, the effective configuration, grammar and test query pins, the schema, rules and applicable `.gitignore` patterns.
- [ ] Run `verification-snapshot` through the CLI with only `snapshot_revision`. Check that the `scan` row holds the hash. Run `verification-changes` and `test-changes` without `snapshot_scan`. Both views must use the current hash. The caller still chooses both revisions.
- [ ] Check that equivalent checkouts at different paths produce the same hash. Change the revision label and edit code, tests and documents. The hash must stay the same.
- [ ] Change each scan input in turn. Test a schema change and a rule change separately with `config.toml` untouched. Both views must return only `unavailable` with `scan-differs`. Check that passing the baseline hash as `snapshot_scan` cannot override the computed hash in the query or either view.
- [ ] Remove a test with a `verifies` link under unchanged settings. Both views must report `complete` and `loss`. Expect `link-lost` in `verification-changes` and `test-removed` in `test-changes`.
- [ ] Test older baselines with caller-supplied labels. Both views must report `unavailable` even if a format 2 label matches the current hash.
- [ ] Update the lean template, this repository's `.mara/` files and the comparison guide. Show how to update an existing project and regenerate the baseline. Use the existing export without a wrapper script.
