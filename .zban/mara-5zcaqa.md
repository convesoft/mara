---
title: Add --output <file> to mara query execute and mara query view
status: todo
type: feature
created_at: 2026-12-23T19:05:09Z
---

Save a complete query or view result for reuse with `--input name=@file`.

On Mara 0.4.1-rc.2, the Increment trial needed six pages for 501 rows. Mara rejected a page as a baseline because the page was a JSON object. The caller had to extract each row's `values` and combine all six pages.

See [REQ-BOUNDED-PAGES](../docs/retrieval.mara.md#01M7BF6HC3AE196XHCMXGKJXFS), [REQ-LEAN-VERIFICATION-SNAPSHOT](../docs/comparison.mara.md#01MAFNKRYEY7TDZ1P74XDVT3JE) and [ADR-BASELINE-EXPORT](../docs/comparison.mara.md#01MAFNKRYEVF45WDC0SX4KVNMR).

## Acceptance

- [ ] Accept `--output <file>` only on `mara query execute` and `mara query view`. Keep inline and file inputs available.
- [ ] Stream every row's `values` array in result order into one JSON array. Omit pagination and metadata. Write `[]` for an empty result.
- [ ] Reject `--limit` and `--cursor` with `--output`. Keep current output and paging without `--output`.
- [ ] Keep diagnostics separate from the file data. Replace the destination atomically on success. On failure, leave any existing file unchanged and no partial file at a new path.
- [ ] Run `mara query view affected-tests --input path=@changed-paths.json --output affected-tests.json` with `[["src/a.rs"],["src/b.rs"]]`. Check that the file contains the same row values as the paged result.
- [ ] Export all 501 rows of a fully scanned lean project in one command. Pass the unchanged file to both views on the candidate revision. Each view must report `complete`.

With the lean rules of export format 3, Mara computes the [scan hash](../docs/comparison.mara.md#what-the-scan-hash-covers) and refuses `snapshot_scan` as an input. Run all three commands with the same Mara build, `.mara/` and `.gitignore` files. Otherwise the views report `unavailable`.

```sh
mara query execute verification-snapshot \
  --input snapshot_revision=base --output baseline.json

mara query view verification-changes \
  --input baseline=@baseline.json --complete baseline \
  --input baseline_revision=base --input snapshot_revision=now

mara query view test-changes \
  --input baseline=@baseline.json --complete baseline \
  --input baseline_revision=base --input snapshot_revision=now
```
