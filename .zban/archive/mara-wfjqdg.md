---
title: Make 20 checks of the code suite fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T22:27:43Z
closed_at: 2026-12-25T22:47:39Z
---

Outcome: 20 checks of the `code` suite of `crates/mara/tests` that could not fail, or failed for too little, fail when the behavior they name breaks.

Unit `strengthen:mara-tests/code` of the slop audit. Findings: mara-tests-03/f4, f6, f8, f9; mara-tests-05/f2, f3; mara-tests-06/f1, f2; mara-tests-07/f1, f2, f7, f8; mara-tests-08/f9, f10; mara-tests-09/f3, f4, f5, f6, f8, f9.

Test code only. No Mara item changes, and every `@mara` marker stays on its test. The tests verify REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, REQ-TEST-DECLARATIONS, REQ-WARN-OUTDATED-PIN, REQ-UPDATE-OUTDATED-PINS, REQ-EXPLAIN-OUTCOMES, REQ-TEMPLATE-GATES-PROVE-READINESS and ADR-GRAMMAR-WATCHDOG-THREAD, among others.

- [x] Strengthen each finding that the code still confirms
- [x] For each, a break of the product passes the old test and fails the new one
- [x] Each changed test passes ten times in a row

## Summary of Changes

All 20 findings are applied in the 11 files of the unit, and `main.rs` of the suite changes as mara-tests-07/f8 names it. No product file changes.

Nulls: 03/f8, 08/f9 (`line`), 09/f4 and `falls_back` of 07/f2 compare the whole node. 03/f4, 08/f9 (`id` and `mid`) and 09/f6 (`grammar`) require the key and then `null`, because the rest of those objects is not under test there.

Where an assertion was replaced, what the old one caught:

- 03/f9: a row with another occurrence than 1 still differs from the expected rows.
- 05/f2: the old delete test also saw a refused edit that made the hidden file readable. The new one compares the mode before it restores it.
- 05/f3, 08/f10 (`duplicate-id`): any other diagnostic still differs from the one expected.
- 06/f1: a load by a program without code links, and a second load on a new thread, both write an event.
- 06/f2: the two requests with the stalling file stay, and a third without it follows. The atom and the message are longer forms of the old text.
- 07/f1: a link from line 13 still differs from lines 6, 10 and 11.
- 07/f2, 07/f7, 09/f9: the old counts and fields are part of the new comparisons.
- 08/f10: the documents other than `docs/req.mara.md` are still compared, now in two spans around the edit by hand.
- 09/f3: the fallback links are compared inside `falls_back`, with the diagnostic of each read.
- 09/f6: the old list and the old count follow from the new lists, which name the language too.

Decisions:

- 06/f1 counts loads with `MARA_TEST_GRAMMAR_EVENTS`, as the daemon suite does. `docs/code.mara.md` promises one load per process. The hook exists only in debug builds, like the other hooks of `facts.rs`.
- 07/f8: `Project::catalog` gives the test catalog to every run and to the daemon. The connection count itself is the one the test already had.
- 09/f3 and 09/f8 keep the grammar server and compare its count with the count after `code add`.

Proof, on Linux arm64 against `cbeeddbe`:

- 37 breaks of the product or the catalog, each by one finding: the old test passed and the new one failed. In the reverse direction, a rename of the grammar's thread fails the old test of 06/f1 and passes the new one.
- The 26 tests ran ten times in a row and passed. The ignored release test for 03/f4 passed once against the real repositories.
- `pnpm run checks:fast` passes. `mara` runs 781 tests before and after. `verification-changes` and `test-changes` give only their `complete` rows, 1280 tests on both sides. 0 markers lost or moved.

Ruled out: breaks switched by an environment variable, because the suite clears the environment. A file in the `TMPDIR` of each run switched them.

## After the first review

- 07/f8: the clients of the project's daemon read the test catalog too, through the `client` helper that every run of the suite uses. With a client that connects before it asks the daemon, the first version passed and this one fails.
- 03/f6: the revision of an inherited tags URL is read at its place, after the repository. A URL with `refs/heads/v0.23.1` passed the first version and fails this one.
- 06/f1: the event file is read only in debug builds, because a release build records no events. There the test keeps its other checks. No release build was run.
- The changed tests passed ten times in a row again, and `pnpm run checks:fast` passes again.
