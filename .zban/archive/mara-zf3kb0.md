---
title: Make the weak tests of five small mara suites fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T22:09:16Z
closed_at: 2026-12-25T22:32:09Z
---

## Goal

Each of the 18 weak tests that the audit found in the suites `reads`, `mcp`, `authoring`, `relink` and `init` of `mara` fails when the behavior it names breaks.

## Context

Audit units `strengthen:mara-tests/<area>` for the five areas: 18 findings in 14 files of `crates/mara/tests`. Mara items whose tests change: REQ-LIST-ITEMS, REQ-READ-NODE, REQ-BOUNDED-PAGES, REQ-DIRECT-NEIGHBOURS, REQ-SEARCH-ITEMS-AND-NARRATIVE, REQ-READS-NEVER-WRITE, REQ-AGENT-GUIDE, REQ-CLI-MCP-PARITY, REQ-WRITERS-SERIALIZED, REQ-CREATE-ITEM, REQ-MOVE-ITEM, REQ-MINIMAL-REWRITE and ADR-LINK-DESTINATION-SPELLING. No item changes.

Only tests change. No timeout changes, and no new check depends on timing, on the order of an unordered result or on the machine.

- [x] Each finding is confirmed in the code, and its test asserts the missed behavior
- [x] For each finding, a change to the product passes the old test and fails the new one
- [x] Each strengthened test passes ten times in a row
- [x] The suites run the same tests by name as before

## Summary of Changes

All 18 findings are applied in 14 test files of `reads`, `mcp`, `authoring`, `relink` and `init`. No product code, test name, `@mara` marker or timeout changes.

Proof, on Linux arm64 against the base `4895a02a`: `pnpm run checks:fast` passed, with the same 781 nextest cases of `mara` by name. Each of the 23 changed tests passed ten times in a row.

Each product change below was active alone, in one build with temporary switches that are gone. The old test passed under each, and the new one failed at the new assertion. Both passed without a change.

| Finding | Product change | Test |
| --- | --- | --- |
| `30/f9` | `item list` gives a wrong line; its human form is empty; a summary holds a preview of the body | `items::lists_every_item_once_in_path_and_source_order`, `items::a_summary_omits_the_body` |
| `31/f1` | `get` omits `next_cursor` on the last page | `nodes::by_id_and_by_mid_alike_without_neighbours` |
| `31/f3` | the cursor key omits the type filter; a list or `get` omits `next_cursor` on the last page | three tests of `paging.rs` |
| `31/f5` | a code link has a wrong line; a filtered list repeats a row; a document's filter returns `refines` for `satisfies` | three tests of `relations.rs` |
| `32/f1` | `--path docs` also takes `docs-extra`; every cursor is null | `search::filters_match_exactly` |
| `32/f7` | the schema reads ignore `--project` | `selection::each_read_uses_only_the_selected_project_among_nested_ones` |
| `32/f9` | the first `item list` creates a file; `relation list` rejects a document | `unchanged::no_read_changes_a_file_of_a_broken_project` |
| `20/f1` | the guide holds a literal `--title`, or names a tool `item_show` | `guide::in_a_project_the_full_guide_names_every_tool_it_needs_and_only_listed_ones` |
| `20/f2` | the bound and unbound sentences are swapped, or the bound one is missing | the same |
| `21/f6` | an invalid result omits `diagnostics`; a fix omits `repairs` | `parity::an_agent_works_through_mcp_as_through_the_cli` |
| `21/f8` | `item_validate` ignores an unknown parameter; the server lists no tool | `parity::undeclared_or_malformed_arguments_are_rejected_before_anything_runs` |
| `22/f2` | a sessionless result has a second content block | `protocol::a_client_without_the_initialize_handshake_gets_the_same_tools_and_results` |
| `22/f5` | a bound server omits `project_convert` | `protocol::every_document_operation_is_a_tool_with_its_arguments_and_options` |
| `22/f6` | the CLI, or MCP, rejects the valid creates as `invalid-argument` | `writers::a_cli_write_and_an_mcp_create_at_once` |
| `01/f1` | any status is allowed; the form of an ID is not checked | `create::refuses_what_the_schema_or_the_identity_rules_do_not_allow` |
| `01/f2` | an insertion before narrative writes no separator, with the read-back check off | `create::starts_at_the_line_given_and_merges_with_no_neighbour` |
| `33/f11` | a moved relative link gets one `../` too many | `moving::rewrites_only_destinations_even_when_labels_and_titles_repeat_them` |
| `19/f9` | `query list` omits `next_cursor`, repeats an entry or renames an invariant; `project init` overwrites the competing file, or fails before its pause | the two changed tests of `init.rs` |

For `33/f11`, both tests ran without the exact comparison of the moved text, which already fails on that change. For `01/f2`, the read-back check refuses such a write in the product, so the change had to turn it off.

Every case the old assertions failed on still fails. Where an assertion moved or a value changed:

- `31/f3`: the cursor of another request is now refused before the edit too, when only the request differs.
- `01/f1`: `REQ-lower` joins `req-lower`, which the prefix check refuses even without a check of the form. The old ID stays, because a product that writes it in uppercase would accept it. The reviews found cases that a fresh title alone loses, so every request runs with the old title `One` too, and one more request covers the collision of an ID proposed from the title. It fails when the product gives such a collision another code.
- `20/f1`: a span outside `prime` is still refused. A span in both is now refused too, unless it is in the written list `PROSE` or is the fenced example.
- `20/f2`: the review found that a search for the sentence with its newlines counts two adjacent copies as one. Whole lines are compared instead. The test fails when every MCP server gets the unbound sentence too.
- `22/f2`: a sessionless result has the field `resultType`, which the old test left out, as it did the block's type and any further block or field.

Ruled out:

- Applying `tool_result` to the sessionless reply as it is. The reply holds `resultType`, so the test requires `complete` and compares the rest.
- Adding the `docs-extra` document to `filter_project`, which the tests of `items.rs` share.
