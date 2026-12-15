---
title: Resolve inline marker links to the declaration shown by get
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-7ztypp
created_at: 2026-12-15T14:22:57Z
---

At b22b191 the worktree CLI read a valid lean project with Rust 0.24.2 pinned. In a source file, put `#[test] fn inline_attr() {} // @mara verifies REQ-ONE` on line 3 and `/* note */ // @mara implements REQ-ONE` on line 5 immediately before `fn after_block() {}`. Both `get` and `relation list` of each source line name the right declaration but list no edge there. From REQ-ONE, both markers point to the file on line 1. An ordinary inline function marker works.

- [ ] Resolve a grammar-level inline marker to the same owner as its source line. Handle leading attributes, comment runs and same-line parent wrappers such as an exported declaration. Preserve genuine file-level owners, declaration nesting, basic-level locations and the marker's own source line.
- [ ] Test both directions of `relation list`, `get` and code facts. Cover the two Rust examples through the real CLI and wrappers through existing syntax fixtures. Preserve near-linear work for long comment runs.
- [ ] Update docs/code.mara.md to use one rule for ownership. Keep the existing marker syntax and byte-preserving rename.

See REQ-CODE-MARKER-LINKS and REQ-NEAR-LINEAR-SCALING.
