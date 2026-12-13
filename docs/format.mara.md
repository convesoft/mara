# Item format

When writing by hand, omit the anchor and use bare target IDs in relation rows. Run `mara project fix` to assign MIDs and link the rows, then `mara project validate`. Keep existing anchors unchanged. This example assumes the goal already exists.

```markdown
# Authentication

How users sign in.

---

<a id="01M1PXP2KGVW5ZF2JGP9K4XE9B"></a>

## Phishing-resistant authentication

| Type      | Requirement |
| --------- | ----------- |
| ID        | REQ-PHISHING-RESISTANT-AUTH |
| Status    | Accepted |
| Contributes to | [GOAL-SECURE-SIGN-IN](product.mara.md#01M1PXQ0R8T4D2VW6YH3KJ5N7A) |

Users must authenticate using phishing-resistant MFA.

### Acceptance criteria

- Passkeys must be supported.

---

<a id="01M1PXP3KGVW5ZF2JGP9K4XE9C"></a>

## Use WebAuthn

| Type | Decision |
| --- | --- |
| ID | ADR-USE-WEBAUTHN |
| Status | Accepted |
| Justifies | [REQ-PHISHING-RESISTANT-AUTH](#01M1PXP2KGVW5ZF2JGP9K4XE9B) |

WebAuthn provides phishing-resistant authentication.

---

Closing narrative that belongs to no item.
```

## Documents and regions

- Use UTF-8 in the configured `*.mara.md` files. Mara skips an initial byte order mark and accepts LF, CRLF, and CR. It skips a file with `invalid-utf8` or more than 4,294,967,295 bytes (`document-too-large`).
- At the start of the file, `---` opens YAML front matter. Mara preserves it, ignores it as narrative, and reports an anchor there as `item-in-front-matter`.
- Separate regions with a thematic break such as `---`, `***`, or `___` outside code. Leave a blank line on each side. In a list or quote, the boundary follows the containing top-level block.
- Start an item with its own MID paragraph. The item extends to the next boundary or the end of the file. Headings do not end items. Items cannot nest. Other regions hold narrative.
- Fence examples. A heading directly followed by a `Type` table with an `ID` or `Status` row can start an item even without a separator. Mara reports `missing-separator` there or at a misplaced anchor paragraph, and `merged-anchor` for an anchor merged into another block.
- Use ATX headings. Underlined headings produce `setext-heading`. Close `script`, `pre`, `style`, and `textarea` in lowercase to avoid `html-end-tag-case` and hidden items.

## Item structure

An item region holds, in order:

1. The MID anchor ([MID anchors](identity.mara.md#mid-anchors)).
2. An ATX heading: the title and nothing else. IDs are never extracted from heading text. A setext heading in its place is reported and read as the heading.
3. The metadata table ([Metadata table](#metadata-table)).
4. The body: all remaining blocks, any Markdown. Every type requires a non-empty body; an item without one is an error (`empty-body`) and still loads.

- Every item has `Type`, `ID` and `Status` rows.
- Anchor, heading and `Type` row make a region an item. Markdown without them is never an item.
- An incomplete item is reported and kept in diagnostics (`incomplete-item`). It is either a region that starts with an anchor but lacks the heading or the `Type` row, or a region that starts with a heading followed by a table with a `Type` row but has no anchor. A paragraph of only inline HTML that is not a MID anchor, such as an anchor with a lowercase MID, before that heading counts as no anchor.
- A `Type` row is a row whose first two cells are `Type` and a value, read as [Metadata table](#metadata-table) reads rows, wherever a region is classified. Without a heading, the table after the block in the heading's place is the metadata table. The heading's place is the first block, or the block after a first anchor, paragraph of inline HTML or paragraph with one merged MID anchor.
- Each problem of a region that is or is meant as an item is reported once: the anchor's form, malformed rows and an empty body also for an incomplete item.
- A region whose first paragraph holds exactly one MID anchor merged with other content is meant as an item. It loads when it has a heading and a `Type` row, and starts at that anchor; text before the anchor is narrative. A MID anchor merged anywhere else makes no item and is reported only as `merged-anchor`.
- Fix adds the missing anchor ([REQ-ONE-FIX-OPERATION](authoring/index.mara.md#01M7BF6GNPRRHNP2TRX7MKZRRH)) only when nothing stands in the anchor's place; a paragraph of inline HTML there stays reported. For a heading that lacks its `---` ([Documents and regions](#documents-and-regions)), it adds the `---` and the anchor, or only the `---` before inline HTML there. An anchor without a heading or a `Type` row stays reported until the author completes the item.

## Metadata table

- The first block after the heading is a two-column GFM table in which every row, the header row included, is `Key | Value`.
- The header row holds the first property; the writer puts `Type` there. Row order is otherwise free.
- A multi-valued property repeats its key row, one value per row. Values are never comma-separated or nested. A row that repeats the key and value of another row is an error.
- `|` inside a value is written `\|`. Column padding is optional. A value is read as written, without surrounding spaces and with `\|` as `|`.
- The table ends at the first blank line. A non-blank line directly after the table is a malformed row and an error (`malformed-row`).
- So is a row without a key or a value, which is not read, and a row of more than two cells, whose first two cells are read as key and value.
- A key the schema does not define for the item's type is an error, even when another type defines it. A value outside a field's allowed set is an error. There is no "allow unknown keys" setting: a new field is declared in the schema.
- Keys and enum values are written as labels derived from schema names: `_` becomes a space and the first letter is capitalized (`derives_from` → `Derives from`, `almost-certain` → `Almost-certain`, type `requirement` → `Requirement`). Reading matches labels case-insensitively: a label matches the name it equals once its ASCII letters are lowercase and its spaces are `_`. Writing uses the derived label.

## Requirements

---

<a id="01M7BF6GYWE2DT7WSXQH2QPNPA"></a>

### A Mara document is its own published form

| Type | Requirement |
| --- | --- |
| ID | REQ-SOURCE-IS-PUBLISHED-FORM |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A Mara document is GitHub-flavoured Markdown that GitHub renders as documentation, with every relation link navigating to its target item. Mara has no export, compilation or second publication format.
