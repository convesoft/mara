---
title: Report what project convert and its test helpers cannot read
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:24:19Z
closed_at: 2026-12-26T08:48:34Z
---

`mara project convert` drops two things it cannot read without a word, and three helpers of its test suite make up an answer when a read fails. The slop audit found four places.

- [x] `tests/convert/main.rs`: `exists`, `stamped` and `finish` fail on a failed read or a malformed reply (`mara-tests-10/f2`).
- [x] `tests/convert/main.rs`: the pause loop retries only while `paused` does not exist (`mara-tests-10/f3`).
- [x] `src/convert/discover.rs`: a document below a directory whose name is not UTF-8 is reported (`mara-src-10/f10`).
- [x] `src/convert/schema.rs`: `flavours`, `fields` or `relations` that is no mapping is reported (`mara-src-12/f8`).

REQ-CONVERT-DIRECTIVE-CORPUS states the outcome of both product fixes: the converter "reports whatever it leaves out". No project that 0.3.0 read whole and that converts today may be refused.

## Summary of Changes

All four places report now. One half of `mara-src-10/f10`, a `.gitignore` that is no regular file, waits for the maintainer in mara-635kdh, because a refusal would stop projects that convert correctly today.

| What failed | On `main` | Now |
| --- | --- | --- |
| `exists` below a directory with mode 0 | Passed as absent | "d/x: Permission denied (os error 13)" |
| A file with mode 0 in a snapshot | Passed as empty | "read <path>/x: Permission denied (os error 13)" |
| A reply cut short, exit status 0 | Passed as null | "the stdout of mara is not JSON (EOF while parsing an object at line 1 column 1)" |
| `paused` with mode 0 | "mara neither pauses nor ends" after 120 s | "read <path>/paused: Permission denied (os error 13)" after 5 ms |
| A document below `caf\xe9/` | Exit 0, left out | Exit 1, `io-error` at the document |
| `flavours`, `fields` or `relations` as text or a list | Exit 0, no entry | Exit 0, an entry at its line |

Still tolerated: a path or marker that does not exist, a child that a signal ended without JSON, and a section that is absent or null in any case, which 0.3.0 read alike. The review found that the first version reported `NULL`. A quoted `"null"` or `""` stays silent as on `main`, because the YAML tree of `convert/yaml.rs` keeps no quotes. The pause loop ends its child and the failed-rename test makes its directory writable again when a test fails.

A directory whose name is not UTF-8 refuses nothing by itself. When the conversion meets one, it walks the project as 0.3.0 did, with the `ignore` crate and the same settings, and refuses each document it finds below such a directory. A directory there that cannot be listed is skipped as on `main`, and mara-ghnrgb asks the maintainer whether to refuse it. A `.gitignore` that cannot be applied there, or a `.mara` that is a link, refuses nothing without a document. The walk stays out of a directory whose `.gitignore` is a FIFO or a device, also through a link, because opening one can block. The third review found that. A document below a directory whose name is not UTF-8 is still left out there, as on `main`, until mara-635kdh is decided. The first version refused both, also where no pattern could match. The review found that. A file whose own name is not UTF-8 stays skipped, because 0.3.0 did not read it either.

## Proof

- `pnpm run checks:fast` passes. 1,080 nextest cases ran, the 1,078 of the base and two new ones, and 253 Vitest cases on both sides. The two new tests fail on the code of `main`.
- 167 projects, each captured as the `convert` suite converts it, were converted with a build of `main` and with this one. For 157 the trees, modes, replies and exit statuses are equal, with generated MIDs numbered. The other 10 are the malformed ones of the new tests.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: refusing every directory whose name is not UTF-8, which would stop projects that convert whole, matching ignore rules on the replaced name, where `caf?/` no longer matches, and matching them in the conversion itself. The second review found that this misses the ignore files above the project and the valid patterns of a file with an invalid one, which 0.3.0 applied. Also ruled out: refusing an unlistable directory there only where an include pattern can match. Three reviews found patterns that each version of that check judged wrong.
