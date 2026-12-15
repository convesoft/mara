# Mara workflow

cli: Run `mara` for arguments. `--project <dir>` sets the project root. Otherwise Mara looks for the nearest `.mara/config.toml` from the working directory upward. Exit status 0 means success, 1 failure or an invalid result, 2 rejected arguments. `--format json` prints one JSON object.
mcp: Tool text holds one JSON object. Operation failures set `isError` to true. An unknown tool causes a JSON-RPC error.
Mara results and operation errors carry `format_version` 1. On failure, `error` holds `code`, `message` and `diagnostics`.
mcp-bound: This server uses one project. Its tools take no `{{--project}}`.
mcp-unbound: Pass `{{--project}}` to override the root found from the server's working directory.

## Find and read

- Documents are the files that `include` in `.mara/config.toml` matches.
- Start with `{{schema list}}`: types, ID prefixes and relations. `{{schema get <name>}}` gives a type's fields and allowed values, or a relation's targets per source type.
- `{{search <query>}}` finds items and narrative by their words; `{{item list}}` lists items. Narrow both with `{{--type}}`, `{{--field}}` `key=value`, `{{--relation}}`, `{{--path}}` and `{{--id}}`.
- `{{get <node>}}` reads an item with its path, line and MID, a whole document, or narrative. A node is an ID, a MID, a path from the project root, or `<path>:<line>`.
- `{{relation list <node>}}` lists relations both ways.
- `{{query list}}` names queries, views, invariants and gates; `{{query execute <name>}}`, `{{query view <name>}}` and `{{query gate <name>}}` run one, and `{{query report <name>}}` explains an outcome.
- Pass the cursor as `{{--cursor}}` for the next page. `{{--limit}}` sets its size.

## Author

Use schema names, as in `{{--field}}` `status=draft`. Name items by ID or MID. Update and delete also accept `<path>:<line>`, as do the source and target of relation edits.

- `{{item create <type> <path>}}` needs `{{--title}}`, `{{--body}}` and `{{--field}}` for `status` and each required field. `{{--id}}` overrides the type prefix plus uppercase title. Mara appends the item or inserts it before `{{--line}}`. It creates missing documents matched by `include`.
- `{{item update <item>}}` sets `{{--title}}` or `{{--body}}`, replaces all values of a field with `{{--field}}`, or clears an optional field with `{{--clear-field}}`.
- `{{relation add <source> <relation> <target>}}` and `{{relation remove <source> <relation> <target>}}` use the forward name to edit the source's table.
- `{{item move <id-or-mid> <path>}}` (`{{--line}}` as for create) and `{{item rename <id-or-mid> <new-id>}}` require an ID or MID and rewrite links to the item.
- `{{item delete <item>}}` is refused while relations, mentions or code markers outside the item name it; its diagnostics give each.
- If a failed edit lists replaced files, run `{{project fix}}`, then `{{project validate}}` and resolve errors before continuing with the item's current ID or MID. Otherwise reread before retrying.

## Repair after hand edits

Handwritten items can omit anchors and use bare target IDs. Here `REQ-SIGN-IN` must exist and the schema must allow the relation.

```markdown
---

## Passkeys replace passwords

| Type | Requirement |
| --- | --- |
| ID | REQ-PASSKEYS |
| Status | Draft |
| Derives from | REQ-SIGN-IN |

Users sign in with a passkey.
```

- Put `---` between blank lines before each item except at the document's start.
- Run `{{project fix}}` once to add missing separators and MID anchors, link bare targets and repair stale document links.
- Never make up a MID, change one, or copy an anchor to another item.
- To mention an item in text, write `[<ID>](#<MID>)` with the MID from `{{get}}`; `{{project fix}}` writes the path.

## Link code

- In files indexed under `[code.languages.<name>]` in `.mara/config.toml`, put only `@mara <relation> <ID>` after the prefix on its own comment line. Use one forward relation and one ID, never a MID. `{{schema get <name>}}` must list the item's type under `code`.
- `{{relation list <node>}}` shows them, `{{project validate}}` reports `invalid-marker` and `unresolved-marker`, and `{{item rename <id-or-mid> <new-id>}}` rewrites markers.

## Validate

- `{{project validate}}` checks the project, or what `{{--path}}` names. `{{item validate <id-or-mid>}}` requires an ID or MID. `{{schema validate}}` checks the schema file. Any error makes the result invalid.
- After changing documents, run `{{project fix}}`, then `{{project validate}}`, and resolve every error.
- `invalid-project` means an error in the configuration or schema, which `{{project validate}}` locates; fix it by hand.
