---
title: Accept the tarballs of a release when grep closes its pipe early
status: done
type: bug
discovered_from: mara-fz321j
created_at: 2026-12-23T11:29:56Z
closed_at: 2026-12-23T21:09:18Z
---

`record keeps the native tarball and the SHA-256 of every tarball verified` in `packages/mara-npm/tests/tarballs.test.ts` failed once in a full `pnpm run checks` and passed alone. The script refused the three tarballs it expects.

`.github/scripts/release-tarballs.sh` pipes `printf` into `grep -Fxq` under `pipefail`. When `grep -q` finds the first line and closes the pipe before `printf` has written the rest, `printf` ends with SIGPIPE and the match counts as none. Inferred from the script, not reproduced.

- [x] Compare the names without a pipe that can close early.

## Summary of Changes

- Cause, confirmed at runtime: the unmodified script refused 2 of 2,800 valid runs on two contended CPUs. An instrumented copy, given a table of 2,000 native packages, logged `pipeline=141 printf=141 grep=0` for a refused tarball. `grep` had found the name, `printf` ended with SIGPIPE, and `pipefail` turned that into no match.
- `record` now looks each name up in an associative array. The file, archive and digest checks are unchanged.
- `record finds every tarball of a long table` in `packages/mara-npm/tests/tarballs.test.ts` failed 5 of 5 runs with the old script and passes with the new one. `PACKAGES` stays below the 128 KiB limit on one variable with 4 KiB pages.
- The new script refused 0 of 2,000 valid runs on two contended CPUs. The old and new scripts gave the same result for 13 valid, invalid and oddly named inputs.
- Tried and dropped: a regression test with 2,000 native packages and one present native tarball, repeated 10 times. It passed with the old script.
- No Mara item governs the script.

## Decisions made

None.
