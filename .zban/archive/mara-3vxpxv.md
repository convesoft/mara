---
title: Compute the verification scan hash in Mara
status: done
type: feature
created_at: 2026-12-23T19:49:42Z
closed_at: 2026-12-23T20:12:50Z
---

Compare two revisions of a lean project without asking callers to compute or pass `snapshot_scan`.

Each caller has to guess which inputs affect discovery. Two callers can give the same scan different labels. In the Increment trial on Mara 0.4.1-rc.2, both views reported `complete` when the schema or rules changed but `config.toml` stayed the same.

The document snapshot cache key includes document content. Reusing it would make a document edit look like a scan change.

See [REQ-LEAN-VERIFICATION-SNAPSHOT](../docs/comparison.mara.md#01MAFNKRYEY7TDZ1P74XDVT3JE), [REQ-LEAN-VERIFICATION-CHANGES](../docs/comparison.mara.md#01MAFNKRYENKY82N9BTQ5A7054), [REQ-LEAN-TEST-CHANGES](../docs/comparison.mara.md#01MAGVTV2Q27G6K5JC1CFTWJWH) and [REQ-LEAN-COMPARISON-UNAVAILABLE](../docs/comparison.mara.md#01MAFNKRYEVJZ9TZRXCX8EMCKQ).

## Acceptance

- [x] Compute the hash in the engine and expose it to Soufflé. Include the engine version relevant to discovery, the effective configuration, grammar and test query pins, the schema, rules and applicable `.gitignore` patterns.
- [x] Run `verification-snapshot` through the CLI with only `snapshot_revision`. Check that the `scan` row holds the hash. Run `verification-changes` and `test-changes` without `snapshot_scan`. Both views must use the current hash. The caller still chooses both revisions.
- [x] Check that equivalent checkouts at different paths produce the same hash. Change the revision label and edit code, tests and documents. The hash must stay the same.
- [x] Change each scan input in turn. Test a schema change and a rule change separately with `config.toml` untouched. Both views must return only `unavailable` with `scan-differs`. Check that passing the baseline hash as `snapshot_scan` cannot override the computed hash in the query or either view.
- [x] Remove a test with a `verifies` link under unchanged settings. Both views must report `complete` and `loss`. Expect `link-lost` in `verification-changes` and `test-removed` in `test-changes`.
- [x] Test older baselines with caller-supplied labels. Both views must report `unavailable` even if a format 2 label matches the current hash.
- [x] Update the lean template, this repository's `.mara/` files and the comparison guide. Show how to update an existing project and regenerate the baseline. Use the existing export without a wrapper script.

## Summary of Changes

- `mara_engine::scan::scan_hash` hashes what decides which items, links and tests Mara finds. `mara.dl` gives it to programs as `scan_hash`. The guide lists [what it covers](../docs/comparison.mara.md#what-the-scan-hash-covers).
- `verification-snapshot` writes format 3 with this hash. It and both comparison views no longer take `snapshot_scan`. The lean template and this repository's `.mara/` have the same rules.
- The guide's script no longer computes a label and now prints the error of a failed page. [The update steps](../docs/comparison.mara.md#update-an-older-project) are new.

Proof:

- `cargo nextest run -p mara-engine scan` changes each setting, the release, the schema, the programs and the ignore patterns, one at a time.
- `cargo nextest run -p mara --test template changes` runs the CLI on lean projects. It covers the same hash in two checkouts and after edits, `scan-differs` alone for each of 14 changed inputs in both views, the refused `snapshot_scan`, format 2 baselines with another label and with the current hash, and the loss of a linked test in both views.
- `cargo nextest run -p mara --test daemon scan_hash` compares a session's hash with that of a new process.
- The installed 0.4.1-rc.2 created a project and exported two baselines, one with the current hash as its label. After the guide's update steps, both views refused both baselines. With a new baseline, the guide's script reported `link-lost` and `test-removed` for a deleted linked test, and `scan-differs` after a rule or ignore pattern changed.

Mara items: REQ-SCAN-HASH and ADR-SCAN-HASH are new. REQ-LEAN-VERIFICATION-SNAPSHOT names the hash.

Ruled out: the key of the document snapshot, which changes with each document edit, and the hash of the loaded grammars, which differs only when the code is incomplete anyway.

## Decisions made

- The fact is named `scan_hash`. Projects of 0.4.1-rc.2 declare `snapshot_scan` themselves, and Mara refuses a second declaration. These projects keep working by label until they are updated.
- The hash holds Mara's release, so a baseline is exported again after each release. Changes to what a grammar finds have landed without a new scanner version.
- Comments and layout of `config.toml` and `.gitignore` files do not count. Every byte of the schema and the programs does.
- `snapshot_scan` is refused as `unlisted-input`. An accepted label without an effect would mislead the caller.
- The export has format 3. A label in format 2 can equal the hash and stand for another scan.
