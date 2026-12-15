---
title: Resolve inline marker links to the declaration shown by get
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-7ztypp
created_at: 2026-12-15T14:22:57Z
closed_at: 2026-12-15T15:51:53Z
---

At b22b191 the worktree CLI read a valid lean project with Rust 0.24.2 pinned. In a source file, put `#[test] fn inline_attr() {} // @mara verifies REQ-ONE` on line 3 and `/* note */ // @mara implements REQ-ONE` on line 5 immediately before `fn after_block() {}`. Both `get` and `relation list` of each source line name the right declaration but list no edge there. From REQ-ONE, both markers point to the file on line 1. An ordinary inline function marker works.

- [x] Resolve a grammar-level inline marker to the same owner as its source line. Handle leading attributes, comment runs and same-line parent wrappers such as an exported declaration. Preserve genuine file-level owners, declaration nesting, basic-level locations and the marker's own source line.
- [x] Test both directions of `relation list`, `get` and code facts. Cover the two Rust examples through the real CLI and wrappers through existing syntax fixtures. Preserve near-linear work for long comment runs.
- [x] Update docs/code.mara.md to use one rule for ownership. Keep the existing marker syntax and byte-preserving rename.

See REQ-CODE-MARKER-LINKS and REQ-NEAR-LINEAR-SCALING.

## Summary of Changes

Trailing comments now use the same line owner as `get`. The real CLI tests cover both Rust examples, both link directions, marker and declaration lines in `code_link`, and rename. The syntax fixture covers an export, a nested attributed declaration, and a block comment continuation.

The regressions failed before the fix and passed afterward. Project and schema validation, the enforcement map, zban check, checks:fast and the exclusive full checks passed after merging 8a63505. The full run includes grammar scaling and work counts.

## Decisions made

- Reuse the owner already resolved for a leading comment or attribute. The forward pass visits that node before any trailing comment on its line.
- Increment the scanner key version so a cursor from the old scan cannot continue through changed code links. Marker syntax stays at version 1.
