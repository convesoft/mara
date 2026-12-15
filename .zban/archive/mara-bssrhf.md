---
title: Refuse item rename and delete when a pinned grammar falls back on relevant code
status: done
type: bug
priority: high
parent: mara-qzp1gd
related:
  - mara-djyqxf
discovered_from: mara-7ztypp
created_at: 2026-12-15T14:14:58Z
closed_at: 2026-12-15T16:35:57Z
---

A basic scan can mistake string contents for a marker or miss a real comment. The alpha.5 review overturned permission to use those results for destructive edits. This blocks 0.4.0.

## Reproduce at 9ca6879

For each case, initialize a separate disposable lean project. Run `item create requirement docs/test.mara.md --id REQ-ONE --title Example --body Example --field Status=Draft`. Append lines 8 through 15 of the repository's `.mara/config.toml` to the project configuration. Start with Rust 0.24.2 cached. Use the direct CLI and set `XDG_CACHE_HOME` to an empty absolute directory only for the fallback command.

1. Put this in `crates/test/src/lib.rs`. With the grammar, `relation list REQ-ONE` shows only line 4. With the empty cache, `item rename REQ-ONE REQ-TWO` exits successfully and changes both lines 2 and 4 despite reporting `unavailable-grammar`. The string now contains different data.

```rust
const SAMPLE: &str = r#"
// @mara implements REQ-ONE
"#;
// @mara implements REQ-ONE
fn example() {}
```

2. In the second project put `fn example() {}// @mara implements REQ-ONE` alone in the same path. With the grammar, `item delete REQ-ONE` refuses with `targeted-item`. With the empty cache, deletion succeeds without a warning. Restore the cache and run `project validate` to see `unresolved-marker`.

## Acceptance

- [x] Refuse both operations before the first write whenever a configured pin falls back on code that could affect the edit. A basic scan finding no marker cannot establish safety. Report the affected grammar, the reason and how to recover. Never download during either operation.
- [x] Keep diagnostic fallback for reads, deliberate basic indexing for unpinned languages and normal edits with a working grammar. A healthy retry changes only the intended spans or refuses a targeted deletion.
- [x] Exercise both cases with missing and damaged assets and timeouts. Compare all project files byte for byte after refusal. Cover the real CLI, daemon and MCP parity and other hosts that support these operations. Retry with a healthy grammar in a fresh process when the old process dropped the pin.
- [x] Replace the expectation at `crates/mara/tests/code/grammar.rs:488` that a stalled rename rewrites the raw string. Update the code reader and authoring documentation and the behavioral checks together.

Mara items: REQ-MINIMAL-REWRITE, REQ-RENAME-ID, REQ-DELETE-ITEM, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-CODE-MARKER-LINKS and REQ-ONLY-CODE-ADD-DOWNLOADS. No waiver.

## Summary of Changes

Rename and delete now refuse before inspecting targets or writing when a pinned grammar falls back for a project file. The diagnostic names the grammar and cause and gives a fresh-process retry. Updated the authoring and code reader requirements.

Reproduced both cases in separate lean projects. Every file stayed byte-identical on refusal. With Rust restored, rename changed only the line 4 marker and deletion reported targeted-item. Regression tests cover missing and damaged assets, timeouts, dropped grammars, warm scans, unpinned code, unused pins, CLI, daemon, MCP, Node and Chromium. Fast and full checks passed, including all 34 selected optimized tests. Mara validation and the enforcement map showed no gaps.

## Decisions made

- Record fallback diagnostics on CodeLayer only for files actually scanned at the basic level because a pin failed. Keep unused pin diagnostics available to readers and unread files on their existing refusal path.
- Refuse before resolving incoming edges so a marker inside a string cannot cause a misleading targeted-item error. Recommend a fresh direct process for retries because the watchdog can drop a grammar for the life of a process.
