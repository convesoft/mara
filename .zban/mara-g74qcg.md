---
title: Explain which scan inputs changed when Mara reports scan-differs
status: todo
type: feature
discovered_from: mara-3vxpxv
created_at: 2026-12-23T20:55:02Z
---

When `verification-changes` and `test-changes` report `unavailable` with `scan-differs`, the two hashes leave an agent to reconstruct which inputs changed.

On Mara `a09b518`, creating a Python environment in a lean JavaScript project changed only the `scan` row of `verification-snapshot`. Both views refused the comparison. Neither named the new `.venv/.gitignore`.

Keep the [scan inputs](../docs/comparison.mara.md#what-the-scan-hash-covers) and the verdict unchanged. Mara computes the hash. Callers never supply it.

See [REQ-SCAN-HASH](../docs/comparison.mara.md#01MAJ7XR48A5434F1TYZW8X9JA), [ADR-SCAN-HASH](../docs/comparison.mara.md#01MAJ7XR8WYG9STNXWCF16WFAK) and [REQ-LEAN-COMPARISON-UNAVAILABLE](../docs/comparison.mara.md#01MAFNKRYEVJZ9TZRXCX8EMCKQ).

## Acceptance

- [ ] In both views, keep `scan-differs` and return only `unavailable` rows when scans differ. Name each changed setting or version and show its old and new values. For a schema, rule program or applicable `.gitignore`, give its project-relative path and say whether it was added, removed or modified.
- [ ] Compare two checkouts of the same commit with the default JavaScript globs, including `**/*.mjs`. In one checkout, run `python3 -m venv --without-pip .venv` with Python 3.14. Both views must identify the added `.venv/.gitignore` containing `*`.
- [ ] Repeat with `.venv/` already in the root `.gitignore` in both checkouts. With the same revision label, the snapshots must be byte-identical. Both views must report `complete`.
- [ ] Remove `**/*.mjs` from `code.languages.javascript.include`. Check that both views identify the removed glob. Also edit a rule in `.mara/rules/invariants.dl`. Both views must explain both changes.
- [ ] Edit only code, tests or documents. The scan hash must stay the same. Both views must report `complete` alongside any findings.
- [ ] If an older baseline lacks the detail to explain a mismatch, say so. Keep the comparison `unavailable`. Never infer a cause from the hashes.
