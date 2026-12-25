---
title: Make the weak tests of the performance, convert and fix suites fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T22:11:18Z
closed_at: 2026-12-25T22:54:20Z
---

## Goal

Each of the 18 weak tests that the audit found in the `performance`, `convert` and `fix` suites of `mara` fails when the behavior it names breaks, and passes when only the internals change.

Mara items whose tests change: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING, REQ-EXPLAIN-OUTCOMES, REQ-TIME-BUDGETS, REQ-READS-DURING-VALIDATION, REQ-CONVERT-DIRECTIVE-CORPUS, ADR-CONVERSION-RERUN, REQ-ONE-FIX-OPERATION. No item changes.

## Context

Audit units `strengthen:mara-tests/performance` (10 findings), `strengthen:mara-tests/convert` (5) and `strengthen:mara-tests/fix` (3), in 11 files of `crates/mara/tests`. Only tests change. No time budget, growth limit or expected work count changes.

- [x] Each finding is confirmed in the code, and its test asserts the missed behavior
- [x] For each finding, a change to the product passes the old check and fails the new one
- [x] For each change detector, a rewrite that keeps the behavior fails the old test and passes the new one
- [x] Each strengthened test passes ten times in a row, but for one round of `reference_budgets` described below
- [x] The crate runs the same tests by name as before

## Summary of Changes

All 18 findings are applied in 11 test files. No product code, test name, `@mara` marker, time budget, growth limit or expected work count changes.

Each change below was made alone, and both versions of the test ran under it. On unchanged code both pass.

| Finding | Change | Old test | New test |
| --- | --- | --- | --- |
| `22/f14` | the usage indents `prime` differently | passes | fails |
| `22/f15` | `schema list` prints JSON without its last brace | passes | fails |
| `22/f15`, `18/f7` | rewrite: a space after each colon of the JSON | fails | passes |
| `22/f16` | results omit `diagnostics` when the grammar is unavailable, or MCP returns empty text | passes | fails |
| `23/f1` | `project validate` runs in direct mode, or is refused | passes | fails |
| `23/f4` | the corpus generator ignores its seed | passes | fails |
| `23/f9` | the first `daemon stop` leaves the daemon running | passes | fails |
| `23/f11` | the baseline, or the cases, count as incomplete | passes | fails |
| `24/f8` | a code line belongs to its file, an edit writes nothing, or a folded title is placed in another document | passes | fails |
| `26/f5` | in copies of both tests, the parent waits 4 s before it joins, against a floor of 3.5 s | passes | fails |
| `26/f6` | in copies of both tests, the validation ends before the count is read | fails | passes |
| `26/f6` | the daemon does not count a read during a validation | fails | fails |
| `09/f10` | labels keep their lower case | passes | fails |
| `09/f12` | the schema is written before its pause | passes | fails |
| `10/f7` | a rerun repeats the omissions of an unchanged document | passes | fails |
| `10/f11` | the conversion skips one document | passes | fails |
| `10/f12` | the process aborts at the size limit | passes | fails |
| `18/f5` | fix rewrites the text of a mention | the two removed checks pass | fails |
| `18/f6` | fix adds a type to an item that lacks only that | passes | fails |

For `18/f5`, the comparison of the whole file already failed under that change, in both versions. The two removed checks read only what the test built. The expected document is now written out.

Proof on Linux: `pnpm run checks:fast` passed with the same 781 nextest cases of `mara` as the base `4895a02a`. `berth --exclusive pnpm nx run mara:test:performance --skip-nx-cache` passed.

The strengthened tests passed ten times in a row, except `reference_budgets`, which only a reference host runs. It passed 9 of 10 runs on `omahawk`. The other missed the 20 ms limit of a read after an edit, by 2 ms. The unchanged test missed that limit too. One run of each version also ended because Soufflé finished before the read did.

Ruled out:

- Requiring the line of a test in `test-execution`. It adds nothing to the case's path, name and state.
- Keeping the signal in `Run` of `convert/main.rs`. Only one check needs it, so `limited` returns the command.

The first review found three checks that the rewrite had weakened. They are restored, and each now fails under its own product change, which the first version of this change passed:

- `18/f6`: validation reports no `incomplete-item` for the two regions of `docs/a.mara.md`, one without a heading and one with a lowercase anchor.
- `22/f15`: `schema list` succeeds with a string as `error`.
- `23/f11`: the `complete` row of `verification-changes` starts with `null`.

These three tests passed ten times in a row again.

The second review found that the daemon's validation in the test of `22/f16` accepted a failed request that carries `unavailable-grammar`. It now goes through the same check as the other probes. With a daemon that refuses validations in that way, the test passed before and fails now, and it passed ten times in a row on unchanged code.

The third review found that the check of `10/f11` ignored the order of the converted documents, which `docs/authoring/writes.mara.md` promises: path order. The check now compares the whole order. With a conversion that swaps its first two documents, the three tests of `convert/stops.rs` passed before and fail now, and they passed ten times in a row on unchanged code.

The fourth review found that the test of `22/f14` counted a probe of a new daemon operation as covered but skipped it. The base refused every daemon operation it did not know. The test now skips only the four operations that it probes apart. With a usage and a probe that name `daemon inspect`, which does not exist, the test passed before and fails now, and it passed ten times in a row on unchanged code.
