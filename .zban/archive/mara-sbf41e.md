---
title: Never count hidden or misattributed test evidence in lean
status: done
type: bug
priority: high
created_at: 2026-12-23T06:55:38Z
closed_at: 2026-12-23T07:27:55Z
---

Released 0.4.1-rc.1 gives passing or clean evidence in three cases that were reproduced with Node's test runner in disposable projects.

- Two tests with computed titles start on one line of a suite. Only the second runs, and `test-results` gives its pass to the first. `tests-passed` passes. This breaks `REQ-LEAN-TEST-RESULTS` in [test results](../docs/results.mara.md).
- A document that is not UTF-8 fails `project validate`, but `verification-snapshot` says that every document was read. A new one hides its contracts, and an existing one looks deleted. This breaks `REQ-LEAN-COMPARISON-UNAVAILABLE` in [compare revisions](../docs/comparison.mara.md).
- Two identical tests on one line run twice and give one `test_declaration` fact, so deleting one leaves the export as it was.

## Tasks

- [x] A case that fits several declarations, also several on one line, proves no linked test in the view, `unmatched-cases` and the gate.
- [x] A document that Mara refuses as a whole makes both sides of a comparison unavailable, with its path, line and reason.
- [x] A fact and the export hold each occurrence of identical tests. A case that fits identical tests proves none.
- [x] The versions of `mara.dl` and the export follow the change, and an older baseline is refused.

## Summary of Changes

- `results.dl`: a case that fits two titles, or identical tests, of one line and suite is `ambiguous` in the view, `unmatched-cases` and the gate.
- `mara.dl` gains `unread_document_reason` and `test_occurrence` and stays at version 2. Documents refused for their encoding or size are now incomplete evidence, with a diagnostic, in every rule program.
- `verification-snapshot` format 2 has a row for each occurrence of a test and each unread document. A baseline of format 1 is `baseline-format`.
- The JavaScript and TypeScript test queries find titles in parentheses, with a type, `await`, `new`, an assignment or a unary operator. New pins wait for the merge: mara-bwxcwt.
- Checked with Node's test runner and the built CLI in disposable projects, against 0.4.1-rc.1 for the first case, and with `pnpm run checks`.

## Decisions made

- Identical tests are numbered in a relation of their own, because a new column would break programs that read `test_declaration` (ADR-TESTS-BY-COUNT).
- A plain title beside a computed one on its line is ambiguous (ADR-FIT-BY-LINE-OR-NAME).
- A baseline of format 1 is refused, because it cannot show what it left out (ADR-TESTS-BY-COUNT).
- Bytes that are not UTF-8 in code files stay legal, as Mara scans code as bytes.

- `mara.dl` stays at version 2 during active development, as the maintainer decided: the new relations change none that a program already reads.
