# Edit items and relations

The authoring commands change one item or relation and rewrite the links to it, without touching other text. REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-MOVE-ITEM, REQ-RENAME-ID, REQ-DELETE-ITEM, REQ-EDIT-RELATIONS, REQ-MINIMAL-REWRITE.

## Sub-features

- `edit-create`, `edit-update`, `edit-move`, `edit-rename`, `edit-delete`, `edit-relation`
- `edit-refused` leaves every file as it was.

## How to get to it (user POV)

- `mara item create|update|move|rename|delete` and `mara relation add|remove`
- The MCP tools `item_create`, `item_update`, `item_move`, `item_rename`, `item_delete`, `relation_add` and `relation_remove`

## Driving it with session

Preconditions: the seed.

- **Move.** `r item move REQ-LOGIN docs/b.mara.md` prints `moved REQ-LOGIN from docs/a.mara.md:14 to docs/b.mara.md:1` and both files. The item is in `docs/b.mara.md` alone, and its link reads `a.mara.md#<MID>`.
- **Rename.** `r item rename REQ-LOGIN REQ-SIGN-IN`. `r get REQ-SIGN-IN` shows the same MID as before, and `r get REQ-LOGIN` exits with 1.
- **Refuse.** `r item delete GOAL-FAST` prints `error[targeted-item]` with the place of the relation, and exits with 1. `$SESSION files "$D"` before and after are equal.
- **Delete.** `r relation remove REQ-SIGN-IN contributes_to GOAL-FAST`, then `r item delete GOAL-FAST`. Both exit with 0.
- **Confirm.** `r project validate`, and `$SESSION files "$D"`.

## Gotchas

- The files are written in the order of the message `wrote …`: the destination of a move first. [verify-writes](../../verify-writes/SKILL.md) checks why.
- To see that other text stays, add some by hand first: a comment, odd spacing, a CRLF file.
