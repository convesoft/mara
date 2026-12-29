---
title: Read Markdown with the same items, links and byte ranges
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
  - mara-b0dx9q
created_at: 2026-12-28T16:33:02Z
closed_at: 2026-12-29T11:13:48Z
---

Implement the pure Markdown reader for prose, headings, tables, links and references, HTML and footnotes. Keep source byte spans and diagnostics. Match pulldown-cmark behavior in Blood without invoking a Rust Mara library.

Mara items: REQ-SOURCE-IS-PUBLISHED-FORM, REQ-REPORT-EVERY-PROBLEM, ADR-MARKDOWN-NATIVE-ITEMS, ADR-MID-IN-HTML-ANCHOR, ADR-RELATIONS-ONLY-IN-TABLE, ADR-PORT-PARITY.

Check in disposable projects. Port the document tests and compare item and link events on the full trial corpus, all reference markdown cases, varied line endings, escaped punctuation, multibyte offsets, HTML and adversarial nesting. Fail on any semantic difference. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-SPANS. Check real projects, generated documents, and the escaped and Unicode examples in addition to the curated cases. A comparison of 2,079 files alone failed to detect two seeded reader faults.

Check in a real document, against Rust, that the link `[a \u{1df95}]` and the footnote `[^\u{1df95}]` resolve to definitions whose labels hold `SS` in place of that character. mara-b0dx9q tested only the folding of the label.

## Proof

`dev verify markdown` passes 42 of 42 checks in 36 s. It compares every event, byte range and value of a document with pulldown-cmark 0.13.6 and `document.rs`, native and as WebAssembly: 12,890 documents of the corpora and 200,000 generated ones, no difference. `dev verify markdown 7 2000000` passes too. It finds 16 planted reader faults, and the growth tests find 4 that only cost time. `dev blood test` passes 164 tests, `dev verify engine` 64 checks, `dev verify blood` 99, `dev verify unicode` 33, and `dev assumptions` passes. All 40 tests of `document/tests.rs` have a counterpart. The U+1DF95 link and footnote are in `HANDMADE` of `reference/markdown/corpora.mjs` and in `words_tests.blood`.

Not run: `dev test`. No Rust or npm source changed.

## Ruled out

- Blood's own Markdown package, for the spans that ADR-PORT-SPANS names.
- Only one letter in the generated code spans: a posting keeps the first place of a word, so no wrong offset showed.
- HTML growth texts whose line starts with `<`: the whole text is one HTML block and never reaches the inline scan.

## Changes after review

- Footnotes that nest pass the white space after them once. `document.rs` trims it again for each of them, so Rust stays quadratic there.
- The search for a backtick after an opening fence stops at the first one. `scan_code_fence` of pulldown-cmark looks for the next LF first, so Rust stays quadratic on lines that end with a lone CR. Both readers still look past a lone CR, so the answers are the same.
- Each has a growth test that fails on the old code, and `dev verify markdown` plants both faults.
- The comparison reads every reference document with the bytes it has, `refuse/not-utf8` included, and every Markdown file of the release commit.
- A missing, cut, changed or extra reply fails the comparison on both sides, with the control `control/replies`. The old rule passes an extra reply to that control.
- The two item tests compare the whole last line and whole words, as in Rust.

`dev verify markdown` passes 48 of 48 checks in 60 s on 214,882 documents, 200,000 of them generated, native and as WebAssembly.

Ruled out: stopping the fence search at a lone CR. It would be linear too, but gives other answers than pulldown-cmark.

## Summary of Changes

`blood/cmark` reads Markdown as pulldown-cmark does and `blood/engine/document` keeps of it what `document.rs` keeps. `dev verify markdown` passes 48 of 48 checks, with a cache for each copy that builds, and stops at an answer that was cut or holds another number of digests.
