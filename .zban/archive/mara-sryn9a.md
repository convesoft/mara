---
title: A case with several places passes a test when Mara knows only one of them
status: done
type: bug
tags:
  - test-results
  - blood
parent: mara-2h3wx1
related:
  - mara-eztx4n
discovered_from: mara-eztx4n
created_at: 2026-12-26T23:16:09Z
closed_at: 2026-12-28T20:48:15Z
---

**Outcome.** A case that could be a test in several files never gives its result to one of them only because Mara finds no test at the other places.

`results read --reporter blood` gives a case each place of a test with its name. `fits_several` in the lean rules (`results.dl`) counts only the places that a `test_declaration` fits. When the file of one place is outside `[code.languages.blood]`, or Blood's grammar cannot parse that test, one place is left, and its test gets the result.

**Seen on 2026-12-26** in a disposable project with the fixture grammar, which indexes `b/*.blood`. `a/a.blood` and `b/b.blood` both declare the test `n.t`. The report has one pass of `n.t`, and both files are a `--source`. `test-results` shows `pass` for the test in `b/b.blood`. With both files indexed, it shows `ambiguous`.

At v0.0.24, Blood's own repository has 2 files, `compiler/lint/rules_tests.blood` and `pkg/html/render_tests.blood`, with 5 tests in all that the grammar does not find.

LSpec's reader places its cases in each `--source` too, so the same rule applies to it. This was not run.

The guide for Blood tells the user to name only indexed files. A fix changes the rule or the rows, and pytest and other runners can name places that hold no test on purpose, so look at each reader first.

- [x] Decide how a query learns that a case has a place without a known test, and record it in a decision.
- [x] Keep such a case from passing any test, with a regression test for a file that is not indexed and one that the grammar cannot parse.

ADR-BLOOD-CASE-LOCATIONS keeps distinct locations within one reported attempt ambiguous. A file without a line can be a candidate without holding a test. Keep those readers and the report rows unchanged. Counting only fitted declarations made the unfound test disappear. Treating every file as a declaration would reject valid LSpec runs. Track the latter reader in mara-7adw0m.

In disposable projects, an unindexed source and a test the grammar misses both gave the other test a pass on c63a0547. Both now show `ambiguous` and fail the gate. The one-source controls pass. `dev checks` passed 1,110 nextest and 220 Vitest cases. `dev checks --variant performance` also passed all 49 enabled performance cases and both wasm checks.

Both comparisons with f7e7369c report `unavailable`. The only changed scan input is the intended rule in `.mara/rules/results.dl`. Inspection of the two complete snapshots retained all 1,279 tests, 795 links, 194 items and 187 relations. The change adds three tests, nine checks and one decision. With that rule in both disposable copies the two comparison views are complete with no losses. The shipped template matches the project copy.

Merged in #455 (a507931e).
