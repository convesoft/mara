---
title: Add --output <file> to mara query execute, mara query view and mara results read
status: done
type: feature
created_at: 2026-12-23T19:05:09Z
closed_at: 2026-12-24T21:46:37Z
---

Save a complete query or view result for reuse with `--input name=@file`.

On Mara 0.4.1-rc.2, the Increment trial needed six pages for 501 rows. Mara rejected a page as a baseline because the page was a JSON object. The caller had to extract each row's `values` and combine all six pages.

In its default format, `mara results read` prints one JSON array of row values to stdout, and callers save it with `> cases.json` for reuse as `--input test_case=@cases.json` ([test results](../docs/results.mara.md)). A failed run then leaves an empty or truncated file where a good one was, and a later view reads it. `--output` gives `mara results read` the same atomic write as the two query commands.

See [REQ-BOUNDED-PAGES](../docs/retrieval.mara.md#01M7BF6HC3AE196XHCMXGKJXFS), [REQ-LEAN-VERIFICATION-SNAPSHOT](../docs/comparison.mara.md#01MAFNKRYEY7TDZ1P74XDVT3JE) and [ADR-BASELINE-EXPORT](../docs/comparison.mara.md#01MAFNKRYEVF45WDC0SX4KVNMR). For `mara results read`, see [REQ-READ-TEST-REPORT](../docs/results.mara.md#01MAF9GSPE1MZA087RS4QKC7E4). The implementing change also updates the sentence under [Report rows](../docs/results.mara.md#report-rows) that says the command writes no file.

## Acceptance

- [x] Accept `--output <file>` only on `mara query execute`, `mara query view` and `mara results read`. Keep inline and file inputs available.
- [x] On the two query commands, stream every row's `values` array in result order into one JSON array. Omit pagination and metadata. Write `[]` for an empty result.
- [x] On the two query commands, reject `--limit` and `--cursor` with `--output`. Keep current output and paging without `--output`.
- [x] Leave the format of `mara results read` unchanged: the file holds the JSON array the command prints to stdout in its default format without `--output`. With `--format json` the file holds the same array, never the `format_version` and `rows` envelope, because `--input test_case=@<file>` takes the array. The two items above do not apply to it, because it has no pages, `--limit` or `--cursor`, and its rows are not wrapped in `values`.
- [x] On all three commands, keep diagnostics separate from the file data. Replace the destination atomically on success. On failure, leave any existing file unchanged and no partial file at a new path.
- [x] Run `mara query view affected-tests --input path=@changed-paths.json --output affected-tests.json` with `[["src/a.rs"],["src/b.rs"]]`. Check that the file contains the same row values as the paged result.
- [x] Export all 501 rows of a fully scanned lean project in one command. Pass the unchanged file to both views on the candidate revision. Each view must report `complete`.
- [x] Run `mara results read` with `--output cases.json` on a report it can read. Check that the file equals what stdout gives in the default format without `--output`. Repeat with `--format json` and check that the file is the same.
- [x] Run `mara results read` on a report it cannot read, with `--output` naming an existing file. Check that the file is unchanged and the command reports its diagnostic.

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

## Summary of Changes

- `--output <file>` on `query execute`, `query view` and `results read` writes every row as one JSON array that `--input <name>=@<file>` takes. The write goes through a temporary file and a rename.
- Only the CLI has the option. MCP, the Node library and browsers keep their inputs, because their `input` takes no file.
- A client that writes the rows a daemon returns was ruled out. A large export would exceed the 64 MiB limit of a daemon message.
- On this repository `affected-tests --output` gave the same 40 rows as six pages. `results read` gave the same 1,153 rows as stdout in both formats, and a broken report left the file unchanged.
- `verification-snapshot --output` exported 2,458 rows in one command, and both comparison views reported `complete`. A test covers the export of 501 rows.
- `pnpm run checks` passes, with both `wasm32` checks and the performance tests.
- Mara items: REQ-OUTPUT-FILE and ADR-OUTPUT-CLI-ONLY are new. REQ-BOUNDED-PAGES, REQ-LEAN-VERIFICATION-SNAPSHOT, ADR-BASELINE-EXPORT and REQ-READ-TEST-REPORT are unchanged.
- Review found that the temporary file was readable by others while it replaced a private file. This is fixed for exports and project edits. Names that start with `.mara-tmp-` are refused, because one could be the temporary file of another write.
- `mara daemon stop` cancels the evaluation of an export. The client then reports `daemon-lost`, and no file is written. Letting the evaluation finish was ruled out, because the stop would wait up to the time limit.
- The daemon created files and directories without regard to a directory's default access control list, so a new export could be readable by others. It now applies no umask there, as the kernel does in direct mode. This covers everything that a request creates through the same helpers.
