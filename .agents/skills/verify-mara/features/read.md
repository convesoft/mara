# Search and read

Search finds items and narrative by their words. The other reads show one node or list items and relations, in pages. REQ-SEARCH-ITEMS-AND-NARRATIVE, REQ-TYPO-TOLERANT-SEARCH, REQ-READ-NODE, REQ-DIRECT-NEIGHBOURS, REQ-LIST-ITEMS, REQ-BOUNDED-PAGES, REQ-NEVER-STALE.

## Sub-features

- `read-search`, `read-get`, `read-list`, `read-relations`, `read-pages`
- `read-fresh` shows an edit made by hand at once.

## How to get to it (user POV)

- `mara search`, `mara get`, `mara item list`, `mara relation list`, `mara schema list|get`
- The MCP tools `search`, `get`, `item_list`, `relation_list`, `schema_list` and `schema_get`

## Driving it with session

Preconditions: the seed.

- **Search.** `r search "sign in"` prints REQ-LOGIN and line 24 with its text.
- **Read.** `r get REQ-LOGIN` prints its MID, revision, fields and body.
- **Neighbours.** `r relation list GOAL-FAST` prints `Contributed to by docs/a.mara.md:14: REQ-LOGIN`.
- **Pages.** `r item list --limit 1` ends with ``more: repeat with `--cursor …` ``. The same command with that cursor prints the other item.
- **Fresh.** `sed -i 's/Users sign in/Users log on/' "$D/project/docs/a.mara.md"`, then `r search "log on"` finds REQ-LOGIN, and `r --no-daemon search "log on"` prints the same.

## Gotchas

- A cursor holds for one state of the project. After an edit it is refused.
- Drive `read-fresh` with a running daemon, which `doctor` shows. In direct mode there is nothing to be stale.
