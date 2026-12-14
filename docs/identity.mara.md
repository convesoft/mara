# Identity and links

For a typed link, [add a relation](authoring/index.mara.md#link-a-requirement-to-a-goal). For a mention in prose, run `mara get <ID>` and use the MID it prints as the link fragment. Run `mara project fix` to fill in the path. To change the ID, use `mara item rename <old-ID> <new-ID>` and leave the anchor intact.

## MID anchors

- A MID is a canonical uppercase 26-character ULID, unique in the project and stored only in an HTML anchor: `<a id="<MID>"></a>`.
- The anchor is its own paragraph, followed by a blank line and the item heading. Reading takes only this exact spelling as an anchor, a misplaced one included: an opening tag alone is none. An anchor merged into another paragraph, placed inside another block, or not followed by a blank line, is an error (`merged-anchor`); an anchor on the last line of a file has no blank line after it. An item whose anchor lacks only that blank line still loads.
- Inside an HTML block, a line that is exactly the anchor, apart from the spaces, tabs and line ending around it, is an anchor placed inside that block, and nothing else there is one. So an anchor line inside an HTML comment or a `script` block is reported too, and an anchor that shares its line with other HTML is not.
- Anchors and links keep the uppercase MID.

## Human-readable IDs

- Every item of every type has exactly one `ID` row, unique in the project. The schema cannot make IDs optional.
- An ID matches `[A-Z][A-Z0-9]*(-[A-Z0-9]+)+` and starts with its type's prefix. Prefer a readable slug: `REQ-PHISHING-RESISTANT-AUTH`.
- The ID is the relation link text, the CLI and MCP handle, and the grep target. It is a renameable alias; the MID is the identity.

## Relations and mentions

- A relation is a metadata row on the source item, keyed by the forward relation name. Inverse names (`Satisfied by`) appear only in reading and navigation.
- The value is a Markdown link: `[<ID>](<relative-path>#<MID>)`, or `[<ID>](#<MID>)` within the same file. A value is a link only when the link is the whole cell, in any form: inline, reference (`[text][label]`, `[label][]` or `[label]`) or autolink. A link's location covers all of its source.
- The fragment MID is the identity. The path is the file that currently contains that MID, relative to the linking file. The link text is the target's current ID.
- A stale path, stale link text or a bare-ID value is a diagnostic.
- Any body or narrative link that is not an absolute URL (one with a scheme, such as `https:`) and whose fragment has MID form is a mention. Its text is free; its target and path are checked like a relation link's. Links in an item's heading count as body links. Typed relations exist only in the metadata table.

## Requirements

---

<a id="01M7BF6H1AN6G9GP3DV62342WJ"></a>

### The MID survives every edit

| Type | Requirement |
| --- | --- |
| ID | REQ-STABLE-IDENTITY |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

An item's MID never changes when its title, ID or file changes, and every link that carries the MID keeps resolving to the item.
