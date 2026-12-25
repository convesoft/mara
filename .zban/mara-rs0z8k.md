---
title: Renaming an item can discard the destination of a link that has a bracket in an HTML attribute
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-4xwfwg
  - mara-j30pfj
created_at: 2026-12-25T15:41:51Z
---

`mara item rename` updates the text of links to the item. When the text of a link holds HTML with a `]` in an attribute, the rename replaces the whole link and drops its destination. The command exits 0 and `project validate` finds nothing wrong, so the lost link goes unnoticed.

```sh
mara --no-daemon project init --template lean
mkdir docs
cat > docs/a.mara.md <<'E'
<a id="01M7FX0A000000000000000001"></a>

## Old

| Type | Requirement |
| --- | --- |
| ID | REQ-OLD |
| Status | Draft |

Body.

---

<a id="01M7FX0B000000000000000001"></a>

## Two

| Type | Requirement |
| --- | --- |
| ID | REQ-TWO |
| Status | Draft |

See [<span data="]">REQ-OLD</span>](#01M7FX0A000000000000000001).
E
mara --no-daemon item rename REQ-OLD REQ-NEW    # exit 0
tail -1 docs/a.mara.md
```

```text
See [REQ-NEW][<span data="].
```

The expected line is `See [<span data="]">REQ-NEW</span>](#01M7FX0A000000000000000001).`

Cause: `relabel` at `crates/mara-engine/src/relink/links.rs:214` looks for the end of the link text with `label_end`, which stops at the `]` inside the attribute. What follows is not `(`, so the link is taken for a shortcut reference and all of it is replaced.

See REQ-RENAME-ID and ADR-READ-BACK-EVERY-EDIT in [authoring](../docs/authoring/index.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the lead of the audit and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] The rename keeps the destination of such a link, or refuses the edit and changes no file
- [ ] A CLI test covers a `]` in an HTML attribute of the link text
