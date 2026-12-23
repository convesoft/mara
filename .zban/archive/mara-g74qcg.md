---
title: Explain which scan inputs changed when Mara reports scan-differs
status: done
type: feature
discovered_from: mara-3vxpxv
created_at: 2026-12-23T20:55:02Z
closed_at: 2026-12-23T21:21:35Z
---

When `verification-changes` and `test-changes` report `unavailable` with `scan-differs`, the two hashes leave an agent to reconstruct which inputs changed.

On Mara `a09b518`, creating a Python environment in a lean JavaScript project changed only the `scan` row of `verification-snapshot`. Both views refused the comparison. Neither named the new `.venv/.gitignore`.

Keep the [scan inputs](../docs/comparison.mara.md#what-the-scan-hash-covers) and the verdict unchanged. Mara computes the hash. Callers never supply it.

See [REQ-SCAN-HASH](../docs/comparison.mara.md#01MAJ7XR48A5434F1TYZW8X9JA), [ADR-SCAN-HASH](../docs/comparison.mara.md#01MAJ7XR8WYG9STNXWCF16WFAK) and [REQ-LEAN-COMPARISON-UNAVAILABLE](../docs/comparison.mara.md#01MAFNKRYEVJZ9TZRXCX8EMCKQ).

## Acceptance

- [x] In both views, keep `scan-differs` and return only `unavailable` rows when scans differ. Name each changed setting or version and show its old and new values. For a schema, rule program or applicable `.gitignore`, give its project-relative path and say whether it was added, removed or modified.
- [x] Compare two checkouts of the same commit with the default JavaScript globs, including `**/*.mjs`. In one checkout, run `python3 -m venv --without-pip .venv` with Python 3.14. Both views must identify the added `.venv/.gitignore` containing `*`.
- [x] Repeat with `.venv/` already in the root `.gitignore` in both checkouts. With the same revision label, the snapshots must be byte-identical. Both views must report `complete`.
- [x] Remove `**/*.mjs` from `code.languages.javascript.include`. Check that both views identify the removed glob. Also edit a rule in `.mara/rules/invariants.dl`. Both views must explain both changes.
- [x] Edit only code, tests or documents. The scan hash must stay the same. Both views must report `complete` alongside any findings.
- [x] If an older baseline lacks the detail to explain a mismatch, say so. Keep the comparison `unavailable`. Never infer a cause from the hashes.

## Summary of Changes

- `mara_engine::scan::scan_inputs` lists each version, setting and file that the scan hash covers, and `scan_hash` hashes that list. `mara.dl` gives the list to programs as `scan_input`.
- `verification-snapshot` exports the list as `snapshot-version`, `snapshot-setting` and `snapshot-file` rows. Beside `scan-differs`, both views return `scan-input-added`, `scan-input-removed` or `scan-input-modified` for each difference.
- Both views return `scan-cause-unknown` if the baseline lacks the list, lost rows or has another format.
- The guide explains [the new reasons](../docs/comparison.mara.md#read-why-a-comparison-is-unavailable) and what to do about an added `.gitignore`.

Proof:

- `cargo nextest run -p mara-engine scan` compares the list and the hash after each changed setting, pin, file and version, and after a swap of two languages.
- `cargo nextest run -p mara --test template changes` compares the exact rows of both views for 16 changed inputs, an environment in one checkout, a removed glob with an edited rule, and baselines without the list or with a lost row.
- A script ran the guide's export on two clones of a new project after `code add javascript`. Python 3.14 created `.venv` in one of them, and both views named the added `.venv/.gitignore`. With `.venv/` ignored in both, the exports were byte-identical and both views were `complete`. Both views named the removed `**/*.mjs` and the edited `invariants.dl`. After edits of code, tests and documents, the hash was the same and both views were `complete` with their findings. A baseline from Mara at `d3d9e47` gave `scan-cause-unknown`.

Mara items: [REQ-SCAN-CHANGES](../docs/comparison.mara.md#01MAJBPJJ7424TQ6Y8HKVCK8F9) and [ADR-SCAN-INPUTS](../docs/comparison.mara.md#01MAJBPJSHV6J4VRGQQGATK7WJ) are new. REQ-LEAN-VERIFICATION-SNAPSHOT names the list.

Ruled out: records named `file` and `setting`. They sort before `snapshot`, so a baseline of only the first page became `baseline-missing` instead of `baseline-truncated`.

## Decisions made

- The hash is computed from the exported list, so it has another value than in earlier development builds. What it covers is the same. A project needs the new `changes.dl` to see the explanations, and that file changes the hash too.
- The export keeps format 3, which no release has written.
- A changed list setting is one row with its whole old and new value. The order of patterns counts, and a row for each pattern could not show it.
- A changed file is named by path only. The caller has both revisions to compare its contents.
- A `.gitignore` file without patterns is no input. Its first pattern makes it `scan-input-added`.
