---
title: Index CSS declarations and comment markers
status: done
type: feature
tags:
  - p2
  - css
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-gk5jhq
related:
  - mara-yfwz0n
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T14:22:07Z
---

Cover `.css` rules and nested at-rules with `/* … */` markers. Show the owning selector or at-rule.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Check closing delimiters, selector lists, nested blocks and comment-like content in string values. Preserve unrelated styles through a marker rename.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `mara code add css` pins tree-sitter-css 0.25.0 and Mara's own tags query, at the commit of `main` that added it (mara-gk5jhq). It indexes `**/*.css`.
- A comment's marker ends before `*/`, at both levels, and the next comment on the line counts at basic level. So `/* @mara implements REQ-A */` works in CSS and in every language with a `*` prefix.
- A declaration name with line breaks, as a selector list, shows each run of whitespace as one space.
- The scanner version is 9, so cached markers are read again.
- [Code links](../docs/code.mara.md) lists the supported forms and their owners.

Checked in a disposable project with an empty cache and the built-in catalog: the download, checksum and pin, the owners in `get` and `relation list`, a marker-like string, a rename that changed only the IDs, and the fallback without the grammar. The tests in `crates/mara/tests/code/css.rs` cover the same behavior. The pull request records the full checks.

Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS and ADR-OWN-TAGS-QUERIES, all unchanged.

## Decisions made

- The closing delimiter is a rule of the scanner, keyed by the comment start, and not a new configuration field. The configuration format stays the same.
- A property and a keyframe block own no marker. The rule or at-rule around them does.
- An at-rule is named by its keyword only. Its line tells two of them apart.
