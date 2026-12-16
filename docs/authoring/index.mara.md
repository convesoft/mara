# Authoring

## Link a requirement to a goal

After the [first steps](../../README.md#first-steps), add a draft requirement to the same file. In these examples, `mara` means the project executable.

```sh
mara item create requirement docs/reviews.mara.md --id REQ-APPROVAL \
	--title 'Require approval' --field status=draft \
	--body 'Block a merge until another person approves the change.'
mara relation add REQ-APPROVAL contributes_to GOAL-REVIEW-EVERY-CHANGE
mara relation list REQ-APPROVAL
mara project validate
```

Look for `Contributes to` in the requirement's table. Before accepting the requirement, [link its basis and automated check](../project.mara.md#ground-a-change-in-a-lean-project).

| Page | Holds |
| --- | --- |
| [Write safety](writes.mara.md) | What a write preserves, write order |

## Writing item text

The writer generates the MID once and preserves the existing anchor on updates and moves.

- A MID is the ULID of the host's time in milliseconds and 80 bits from the operating system's random source.
- New lines take the line ending of the document's first line, LF without one; a row added to a table takes that of the table's last row.
- The built-in keys are written `Type`, `ID` and `Status`, the `Type` row as the header row.
- A title or cell value that is empty, holds a line break, or starts or ends with a space or tab is refused, since it would not read back. A cell writes `|` as `\|`; a heading escapes a closing run of `#`.
- Link text escapes ASCII punctuation other than `-` with a backslash, so a valid ID is written as it is. A link path percent-encodes controls, the space and `"%&#?()<>\|:`, which validation decodes; other characters stay as written. An encoded `:` keeps the part before it from reading as a URL scheme.
- An item is inserted at a line start as a region of its own: a `---` line with a blank line on each side before it, unless an existing one is there or only front matter precedes it, and after it, unless it ends the file. A closing front matter line without a line ending gets one. Removing an item removes one separator with it, the one after it when the item comes first, so no file starts with `---` ([Documents and regions](../format.mara.md#documents-and-regions)). Text before a merged anchor on its line stays, and a line right after the item keeps a blank line before it.

Before writing, Mara parses the result again. It refuses an edit that would change surrounding blocks, front matter, references, or items outside the intended edit. Link and footnote definitions can affect the whole document. Resolve a conflict before retrying.

## Move and rename edits

- `item move <id-or-mid> <path> [--line <n>]` takes a path relative to the project root. Use the destination's line numbers before the move. To move an item to the top of a file that starts with an anchor, pass `--line 1`. The [same positions](#single-file-write-requests-and-results) work for create and move.
- A destination that is no document yet is created when it would be an input ([Project inputs](../engine.mara.md#project-inputs)); otherwise the move is refused with `not-an-input`, or `symbolic-link` for a link on its path.
- Only paths that need to change are rewritten. The item keeps its line endings, link labels, titles, queries and fragments. Absolute paths and external URLs stay as written.
- Moving from `docs/a.mara.md` to `docs/sub/c.mara.md` changes `[Read](overview.txt)` to `[Read](../overview.txt)` and `![Example](example.svg)` to `![Example](../example.svg)`. A shared definition inside the item changes once.
- If Mara cannot locate the destination or identify the target, the move fails with `unreadable-edit`. Before moving a link such as `[Details](#details)` to another file, name the document or use the item's MID ([ADR-LINK-DESTINATION-SPELLING](#01M9T422663KPJ3DZM8CKXDSNN)).
- A link, image or footnote reference of the moved item that uses a definition outside the item, after its last block or at the end of the page, refuses the move with `unreadable-edit` at that reference: the definition would stay behind.
- A move to where the item is, a line among the blank lines and separators around it, writes no item.
- An ID or MID that several items have is refused with `ambiguous-item`, except for the two copies that an interrupted move leaves ([Write procedure](writes.mara.md#write-procedure)).
- `item rename <id-or-mid> <new-id>`: a new ID without the form of [Human-readable IDs](../identity.mara.md#human-readable-ids) is rejected with `invalid-argument`; one without the prefix of the item's type, or that another item has, is refused with the code of the diagnostic it would cause, `wrong-id-prefix` or `duplicate-id`. An item without an `ID` row is refused with `missing-row`.
- A rename rewrites the `ID` rows that hold the old ID, the text of each mention that reads exactly the old ID and the text of each relation link to the item that does not read the new ID. Inside the brackets, the old text written once as it reads is replaced, so emphasis stays; otherwise the whole text is. A collapsed or shortcut reference becomes the full reference `[<new ID>][<label>]`, which uses the same definition.
- Both results hold the item as `get` summarizes it, where it is afterwards, `files` in write order and the inventory's `diagnostics`; a move adds `from` with its former path and line, a rename `old_id`.

## Single-file write requests and results

| Operation | Takes |
| --- | --- |
| `item create` | A type, a document path, `--title`, `--body`, `--id`, `--field <key>=<value>` (repeatable), `--line <n>` |
| `item update` | An item, and at least one of `--title`, `--field <key>=<value>` (repeatable), `--clear-field <name>` (repeatable), `--body` |
| `item delete` | An item |
| `relation add`, `relation remove` | A source item, a relation name, a target item |

- An item is named by its ID, its MID or `<path>:<line>`, as [Read results](../retrieval.mara.md#read-results) names a node. Type, relation, key and enum or `Status` value names match as labels do ([Metadata table](../format.mara.md#metadata-table)); values are written as labels.
- `Status` is a `--field` key. `--field type=…` and `--field id=…` are rejected arguments: the type is fixed at creation, and `item rename` changes the ID. `item create` needs `--title` and `--body`.
- Each operation runs the write procedure ([Write procedure](writes.mara.md#write-procedure)) and writes one document. The engine computes the edit and reads it back; the host checks a new document's path, generates the MID and writes.
- A result is a JSON object of `format_version` (1), `item`, the node of the item created, updated or deleted, or of the relation's source, as written (as it was, for a delete), and `files`, the paths written. A relation result adds `relation` (the forward name), `target` (a node) and `line`, that of the row written or removed. The human form is one line.
- An update that changes no byte writes nothing, and its `files` is empty.

Create:

- An ID given must have the form of [Human-readable IDs](../identity.mara.md#human-readable-ids), the type's prefix, and belong to no item. Without one, the proposal is the prefix, then the title's ASCII letters and digits in uppercase, each run of other characters one `-`: "Phishing-resistant auth" gives `REQ-PHISHING-RESISTANT-AUTH`. A proposal that is no valid ID or that an item has is refused, asking for `--id`.
- The rows are `Type`, `ID`, `Status`, then the fields in the order given. `Status` and every required field must be given, and the body must hold text.
- The heading level is that of the nearest item before the position, else after it, else 2.
- `--line <n>` inserts before line `n`, counting from 1. You can name an item's anchor line or the separator before it. To append, omit `--line` or give the line after the last. Mara returns `invalid-position` for later lines or positions strictly inside an item. It keeps front matter first and adds [separators](#writing-item-text) as needed.
- A path that no document has is created when it would be an input, as for a move ([Move and rename edits](#move-and-rename-edits)); otherwise the create is refused with `not-an-input`, or `symbolic-link` for a link on its path.

Update:

- `--field` replaces values in row order and removes surplus rows. Mara appends extra values after the last remaining row, even when that row is malformed. Mara refuses relation keys, undeclared fields and values outside the allowed set.
- `--clear-field` removes every row of an optional field declared for the item's type. If the field is absent, nothing changes. If you clear the header, the first surviving row becomes the header.
- Edit undeclared rows by hand. For example, clearing `aliases` leaves a misspelled `Alias` row in place. If a malformed row prevents header promotion, repair it before retrying.
- Mara rejects attempts to clear `Type`, `ID`, `Status` or a field the request also sets. An empty `--field` value is also a rejected argument. Clearing a required field, a relation or an undeclared key fails with `invalid-item`.
- The title replaces the heading's text and keeps its level and markers; the body replaces the blocks after the table.

Create and update:

- A value outside a field's allowed set, several values of a single-valued key, and a value given twice are refused, as validation would report them ([Built-in checks](../validation.mara.md#built-in-checks)). Links in a title or body are not checked; validation reports them.
- A title or body after which the item would not read back as one item, or would read a parse problem it lacked, is refused with `unreadable-edit`: a thematic break, an anchor, or a heading followed by an item's table in a body, or a setext underline. A missing separator is named before the problems it brings.
- A body that ends inside an open fenced code block is written when nothing follows the item; any later item after it is then refused until the fence is closed.

Delete:

- Each incoming relation or mention from another item or from narrative is a diagnostic of the refusal, at its link. The item's links to itself do not count. The document stays, also when it is left empty.

Relations:

- `relation add` writes `| <Label> | [<ID>](<path>#<MID>) |` after the source table's last row ([Relations and mentions](../identity.mara.md#relations-and-mentions)). It is refused when the schema does not lead the relation from the source's type to the target's, when the source already has that row, and when the target has no ID. A cycle of an acyclic relation is left to validation.
- `relation remove` deletes every row of that relation on the source whose link targets the target's MID, whatever its path or text. Both are refused with `invalid-item` when the source's type is no source of the relation, whose rows of that name are fields or undeclared keys.
- An inverse name is refused with the forward request, `mara relation <verb> <target> <forward name> <source>`.

Failure codes, besides those of [Operations](../hosts.mara.md#operations):

| Code | Failure |
| --- | --- |
| `invalid-item` | The request would write an item or row that the schema or the identity rules do not allow, or a relation row that is there already |
| `inverse-relation` | A relation given by its inverse name; the message names the forward request |
| `targeted-item` | A delete of an item that another item or narrative targets; `diagnostics` holds each link |
| `missing-relation` | A `relation remove` of a row the source does not have |

## Fix repairs

`project fix` takes no argument and refuses a project whose configuration or schema has an error, as every operation but validation does ([Project configuration](../project.mara.md#project-configuration)). It repairs these problems and no other:

| Problem | Repair |
| --- | --- |
| `incomplete-item` of a region that starts with a heading followed by a table with a `Type` row | An anchor with a new MID that no item has, and a blank line, before the heading, in a splice that holds the whole region |
| `missing-separator` | A `---` line before the anchor, with a blank line on each side; before a heading, in the splice of that region's anchor; before inline HTML in the heading's place, alone |
| `merged-anchor` of an anchor that lacks only the blank line after it | That blank line |
| `setext-heading` of one line of text in an item's heading place | An ATX heading of the same level and text |
| `bare-id-value` that names one item | The relation link to it ([Writing item text](#writing-item-text)) |
| `stale-link-path` or `stale-link-text` of a relation | The [canonical link](#writing-item-text) without a query or title. Use the target's ID or keep the link text if the target has no ID. |
| `stale-link-path` of a mention | Replace only the path. Keep the query, fragment, title and label as written. For a reference link, edit the definition once in a splice with all its users. |

- Fix leaves valid mentions and relations unchanged, including their queries and titles.
- A mention needs a [unique literal destination](#01M9T422663KPJ3DZM8CKXDSNN). Fix skips ambiguous destinations and those written with backslash escapes or character references. Validation still reports them.
- An item that gets its anchor has its heading, relation values and mentions repaired in the same run, and a bare ID may name it, so one run leaves none of these problems.
- It writes the changed documents in path order. Each document's repairs depend on no other document, so a rerun completes an interrupted fix. A document whose repairs would not read back refuses the whole fix with `unreadable-edit`.
- The result is `format_version` (1), `repairs` and `repairs_total`. A repair is the problem's `code`, `path`, `line` before the fix and `message`; `repairs` holds the first in path and line order that fit in 8,192 bytes of JSON. The human form prints each as `<path>:<line>: fixed[<code>]: <message>`, then the counts. Exit status 0.

## Requirements

---

<a id="01M7BF6GKV9FQZBDWDZQJVE164"></a>

### Create an item

| Type | Requirement |
| --- | --- |
| ID | REQ-CREATE-ITEM |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Mara creates a complete item with a new MID at the end of a document or before a given line. It creates a missing document if the path matches the [project inputs](../engine.mara.md#project-inputs). The caller supplies an ID or accepts one proposed from the type prefix and a title slug, and never supplies a MID.

To insert before an item, use its anchor line. If only the anchor is missing, use the heading line. Create and move return `invalid-position` without writing any file if the insertion would split either region before the end of its last block.

---

<a id="01M7BF6GM3N7AHGMTQ9JMT69ZP"></a>

### Update an item

| Type | Requirement |
| --- | --- |
| ID | REQ-UPDATE-ITEM |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

An update replaces only the requested title, field values or body. It preserves the item's MID, type and relations. Every untargeted row stays in the table byte for byte, including malformed rows.

A body can include whitespace and link definitions after its last block. Repeating the same update leaves those bytes in place. A later body replacement preserves them as page text.

---

<a id="01M7BF6GMB197M9NE49NZN0A29"></a>

### Move an item

| Type | Requirement |
| --- | --- |
| ID | REQ-MOVE-ITEM |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A move uses the [same insertion positions as create](#01M7BF6GKV9FQZBDWDZQJVE164) and keeps the item's MID and content. Inbound links and self-links follow the item. Each other link, image or footnote reference in the item keeps its target, or Mara refuses the move before writing any file.

---

<a id="01M7BF6GMNEZ9PYCWYKQZGY9YN"></a>

### Rename an ID

| Type | Requirement |
| --- | --- |
| ID | REQ-RENAME-ID |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Renaming an ID keeps the MID and rewrites the text of every inbound relation link, every mention whose text is exactly the old ID, and every code marker that names the old ID. The old ID no longer resolves. A rename requires a [scan at the configured level](../code.mara.md#01M7BF6GPD85NN3TCFJE7RCKWB) for every code file.

---

<a id="01M7BF6GMX0QVD78B1ZTMY7PKF"></a>

### Delete an item

| Type | Requirement |
| --- | --- |
| ID | REQ-DELETE-ITEM |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Before checking targets, `item delete` requires a [scan at the configured level](../code.mara.md#01M7BF6GPD85NN3TCFJE7RCKWB) for every code file. Deleting an item is refused while a relation or mention in another item or in narrative targets its MID, or a code marker names its ID. The refusal lists each such location.

---

<a id="01M7BF6GN8DJ66NPBMQK83H9PW"></a>

### Add and remove relations

| Type | Requirement |
| --- | --- |
| ID | REQ-EDIT-RELATIONS |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Adding a relation appends one canonical link after the last physical row, including its padding, only if the schema allows the source and target types. Removing a relation deletes all rows that match the forward name and target MID, or refuses the whole edit if any match has extra cells or header promotion would skip a row or change the delimiter width. Both operations reject inverse names and give the forward request.

---

<a id="01M7BF6GNPRRHNP2TRX7MKZRRH"></a>

### One fix operation repairs source

| Type | Requirement |
| --- | --- |
| ID | REQ-ONE-FIX-OPERATION |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A single explicit fix operation adds the anchor an item lacks and rewrites bare-ID relation values, stale link paths and link text, and malformed item formatting. It never deletes an item and never supplies a missing heading, type or ID. No other operation repairs source.

---

## Decisions

---

<a id="01M7FH6HEWNYQ66F5KE912BQSM"></a>

### Read every edit back before writing it

| Type | Decision |
| --- | --- |
| ID | ADR-READ-BACK-EVERY-EDIT |
| Status | Accepted |
| Justifies | [REQ-MINIMAL-REWRITE](writes.mara.md#01M7BF6HHH01T5XJNAF7DM433R) |

- Parse the proposed bytes before writing. Reject edits that change the meaning of surrounding Markdown.
- Check the original parse before replacing a body. In a `script`, `pre`, `style`, or `textarea` block, GitHub ends the block on the first line with any of those closing tags, in any case. Mara's parser needs the matching lowercase tag on that line. A later match can hide the next region from both the original parse and the read-back.
- Report `html-end-tag-case` for the matching tag in another case and `html-end-tag-mismatch` for a different tag. Return `unreadable-edit` at that line if create or update would introduce the problem or if an update would replace the affected body. Allow title and field edits that preserve the body and edits to other bodies.
- Refuse delete, move, and rename with `unreadable-edit` if any document has either problem. A hidden reference can use a definition outside the block, so searching the hidden text for a MID would miss inbound links.
- Check every reference in the proposed fix, including those between a shared definition and its users. A repaired mention keeps its kind, query, fragment and title. A repaired relation must read as the canonical link.
- Refuse the whole fix if another reference would change, including an image that uses the same definition. A check outside the replaced bytes would miss these changes.
- Resolve each footnote to the first definition in document order using the Markdown parser’s whitespace rules and Unicode case folding. Preserve the label spelling. Lowercasing alone can miss that `[^SS]` uses an earlier `[^ß]` definition.
- Refuse a new item that uses a footnote definition outside it. Refuse an edit that deletes or shadows the target of an untouched reference, even if another definition matches.
- When an update or repair replaces a shared definition, keep it in the same replacement with the same Markdown structure, text and resolved links. Spaces after `[^n]:` can change. Comparing trimmed lines would miss a hard break or a change to indented code.
- Compare each shared definition once in the checked parse. If the number of matching definitions changes in a replacement, refuse it because another copy could have taken the first one’s place.
- Check the parsed region boundary. A top-level thematic break in an item body ends the region even if only whitespace or link definitions follow. Checking for a second item or paragraph misses that case.
- Recognize a body retry only at complete link definition boundaries. A line break can separate a destination from its title, even when an earlier definition shadows that label.
- Use one locked session for authoring and repair. Check every document against the original snapshot before replacing any file. Reuse the engine's checked parse for single-file edits and check code markers during rename planning.
- Checking each file just before replacing it could leave earlier files changed when a later edit fails to read back.
- Enumerating special cases for open fences, HTML, and references missed interactions between blocks.
- Refuse the entire relation removal if any matching row has extra cells. Deleting the row would discard user data. Promote only the next surviving physical row with the original delimiter. Changing the column count can hide or create links in unchanged rows.

---

<a id="01M9T422663KPJ3DZM8CKXDSNN"></a>

### Locate link paths once for fix and move

| Type | Decision |
| --- | --- |
| ID | ADR-LINK-DESTINATION-SPELLING |
| Status | Accepted |
| Justifies | [REQ-ONE-FIX-OPERATION](#01M7BF6GNPRRHNP2TRX7MKZRRH) |
| Justifies | [REQ-MOVE-ITEM](#01M7BF6GMB197M9NE49NZN0A29) |
| Enforcement | Behavioral |

Use the Markdown parser’s spans for links, images and definitions. Fix checks the destination after the last child of the link label or after the definition label. A bracket in code, an image, an HTML attribute or a comment can look like the end of the label.

Fix skips a mention unless its full destination appears literally and only once in the link or definition. A copy in the title or label can make the match ambiguous. A skipped mention counts as zero repairs and keeps its diagnostic.

Move matches the destination after the label and accepts backslash escapes of ASCII punctuation.

For a move between files, refuse a fragment such as `#details` without a path or MID. The heading could move with the item or stay in the source. Guessing can silently change the target.

Using the move rule for fix would rewrite escaped paths during repair. Requiring literal paths for moves would reject escaped punctuation.
