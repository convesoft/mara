---
title: Give Python markers on a decorator line and at the end of a function to that function
status: todo
type: bug
tags:
  - python
discovered_from: mara-d0qtms
created_at: 2026-12-23T11:39:39Z
---

At grammar level, two kinds of Python markers are lost or get the wrong owner. Both happen on `main` with the shipped grammar and no test query.

```python
@dec  # @mara implements REQ-A
def one(): pass

def two():
    pass
    # @mara implements REQ-B

def three(): pass
```

- `mara relation list REQ-A` shows no link, and no diagnostic says so. tree-sitter puts the comment inside the `decorator` node, and `nodes()` in `crates/mara/src/grammar.rs` does not look into attributes.
- `mara relation list REQ-B` shows `three`. The grammar ends the function `two` before the comment, so the marker takes the next declaration.

- [ ] Find the comments inside an attribute.
- [ ] Give an indented comment at the end of a block to the function of that block.

See [index code comments](../docs/code.mara.md#index-code-comments) and REQ-CODE-MARKER-LINKS.
