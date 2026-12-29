---
title: Decide which text after the title of a passed LSpec test Mara accepts
status: done
type: task
tags:
  - maintainer
  - slop-audit
discovered_from: mara-z9tqq2
created_at: 2026-12-25T22:18:54Z
closed_at: 2026-12-29T13:41:07Z
---

**Question.** Should `mara results read --reporter lspec` limit the dim text that it accepts between the title of a passed test and its time?

**Today.** Mara reads any dim text there as the result of a property and leaves it out of the title. A passed test whose own title ends in dim text, as `works` and then `extra` in dim, is read as a test with the title `works`. The audit finding mara-src-08/f10 asks to refuse that title.

**What the project settles.** ADR-LSPEC-CONSOLE-REPORT refuses "a title, message or reason with colors of its own" but names no form for the result of a passed test. The fixtures show one: `(100 tests, seed 15057146374428803004)`.

**What LSpec writes.** At commit `b12338b`, which wrote the fixtures, `formatReport` in `LSpec/Processors.lean` prints the `summary` of any passed result in dim before the time. LSpec's own properties give `({n} tests, seed {s})`. The type class `IsTest` is public, and a project's own instance can return `TestResult.pass` with any summary.

**Options.**

1. Keep the reader. A title that imitates this form has the same bytes as a test with a summary, so Mara cannot tell them apart. State this limit on the results page.
2. Accept only `(<n> tests, seed <n>)`. This refuses a valid report of a project that has its own `IsTest` instance with a summary, and any later LSpec that words its result in another way.

**Recommendation.** Option 1. Only an author who writes LSpec's own escape sequences into a title meets the problem, while option 2 can refuse valid reports.

- [x] Choose an option.
- [x] Record it in ADR-LSPEC-CONSOLE-REPORT, and change `crates/mara/src/cli/results/lspec.rs` if the choice is option 2.

## Decision of 2026-12-29

The maintainer chose option 1. The reader stays as it is.

## Summary of Changes

ADR-LSPEC-CONSOLE-REPORT and the LSpec section of docs/results.mara.md state the limit. Check: `mara project validate`.
