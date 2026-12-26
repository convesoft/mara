---
title: Report what mara and its init tests hide when a read or a line number fails
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T08:00:52Z
closed_at: 2026-12-26T08:19:01Z
---

One outcome: `mara get` names the line that the caller asked for when the number is too large to hold, and the `init` suite reports a file or link that it cannot read. The slop audit found five places where a failure is hidden. This issue decides each of them.

- [x] `tree` in `crates/mara/tests/init.rs` records a symbolic link by its target and fails on a file it cannot read (`mara-tests-19/f8`).
- [x] The pause loop of the `init` suite retries only while `paused` does not exist (`mara-tests-19/f13`).
- [x] `get` of a code line past `usize::MAX` names that line in its error (`mara-src-07/f13`).
- [x] `print` in `crates/mara/src/cli.rs` ignores every failed write (`mara-src-01/f7`): decide whether an accepted item covers the fix.
- [x] `root` in `crates/mara/src/cli/init.rs` calls a path whose metadata it cannot read "not a directory" (`mara-src-06/f4`): decide whether an accepted item covers the fix.

`mara get` prints the largest number that the host's `usize` holds: 18446744073709551615 natively and 4294967295 in the browser. REQ-SAME-RESULT-ON-EVERY-HOST says: "Given the same file contents, every host returns the same result for an operation it supports."

## Summary of Changes

Two findings are applied, one was already fixed, and two wait for the maintainer.

| Finding | What failed | On `main` | Now |
| --- | --- | --- | --- |
| `mara-tests-19/f8` | A file with mode 0 | Passed | "read <path>/secret: Permission denied (os error 13)" |
| `mara-tests-19/f8` | A dangling link that got another target and the same modification time | No change reported | The link is reported as changed |
| `mara-src-07/f13` | `get src/step:123456789012345678901234567890` | "src/step has no line 18446744073709551615" | "src/step has no line 123456789012345678901234567890" |
| `mara-src-07/f13` | `get src/login.rs:5000000000` in the browser | "src/login.rs has no line 4294967295", where the CLI names 5000000000 | Both name 5000000000 |

- `mara-tests-19/f13` was fixed by pull request 403, which moved the loop to `crates/mara/tests/support/pauses.rs`.
- `mara-src-01/f7` is skipped. No item or page says what happens when stdout cannot be written. The question is mara-ej5yqc.
- `mara-src-06/f4` is skipped. No item or page states the message, and only a race reaches the failure: `main` already names the cause for a directory without search permission. The question is mara-r12x8t.

The ground for `mara-src-07/f13` is REQ-SAME-RESULT-ON-EVERY-HOST. The error gives the number without leading zeros, as it does for a small number. A binary file is still refused with `invalid-utf8` before the line is looked up.

## Proof

- `pnpm run checks:fast` passes with 1,079 nextest and 253 Vitest cases. The base ran 1,078 and 253. No case name is lost. The new one is `nodes::a_missing_line_of_code_is_named_however_large` in the `reads` suite. It and `browser_unavailable`, which got one more request, fail without the fix.
- `library_timing` failed once in the run of the base, on a busy laptop: the event loop waited 294 ms where 200 ms is the limit. It passes in both later runs.
- `mara-wasm:lint:wasm32` passes. `verification-changes` and `test-changes` report only their `complete` rows. No marker is lost or moved, and one is added to `browser_unavailable`.

Ruled out: a refusal at the place where the number is parsed, because a binary file would then report `unknown-node` instead of `invalid-utf8`.
