# Agent guidance

## Both versions on one machine

The 0.3.0 skill and MCP server read only the `:::mara` format; this version reads only its own and converts the other ([migration](migration.mara.md#steps)). While both are in use:

- Run every command of this version through one exact launcher, `npx -y @convesoft/mara@<version>` with the exact prerelease version, or a project's exact dependency (`npx mara`): a bare `mara` may resolve to an installed 0.3.0. The MCP server, `prime` and `--version` use the same launcher, `npx -y @convesoft/mara@<version> mcp --project <root>` and `npx -y @convesoft/mara@<version> prime`.
- Launch the MCP server per project, pinned to the version that project's format needs: `npx -y @convesoft/mara@0.3.0 mcp --project <root>` for a 0.3.0 project. Give the two servers different names in a client that has both.
- Install the 0.3.0 skill in the scope of each 0.3.0 project: in a converted project it teaches the format the documents no longer use, and this version's guide comes from `prime` and the server instructions ([Choose the guide](#choose-the-guide)). If you installed it for your user, move it into the 0.3.0 projects and disable or remove the user-scoped copy. Replace a converted project's references to the skill with the `prime` command above.
- A 0.3.0 tool pointed at a converted project that still holds `.mara/project.toml` reads its documents as narrative without items, reports no format mismatch and can write `:::mara` blocks into them; step 8 of the migration removes that file. In this version, operations on legacy documents and schema reject the project with `legacy-project`. The CLI and MCP guides give conversion instructions.

## Choose the guide

Run `mara prime` from the project root. If you use MCP, read the server instructions when the session starts. Both guides start with `# Mara workflow`. Use `schema list` for the project's vocabulary and `schema get` for legal fields and endpoints.

| Starting directory | Guide |
| --- | --- |
| Current project | Find items, author and repair them, link code, and validate |
| No project | Initialize with the default or a named template |
| 0.3.0 project | Convert with `project convert` |

- `mara prime --format json` returns `format_version` 1 and `text`. Other selection errors fail the command. An explicit directory without a project gets the initialization note.
- Start `mara mcp --project <root>` to fix the project. Without that option, pass `project` on a tool call to select another worktree. If project selection fails at startup, the server sends no instructions and each call reports the error.

## Requirements

---

<a id="01M7BGRHWB2MGXEY5G41YP8E0G"></a>

### Mara teaches agents its own workflow

| Type | Requirement |
| --- | --- |
| ID | REQ-AGENT-GUIDE |
| Status | Accepted |
| Contributes to | [GOAL-BOUNDED-CONTEXT](product.mara.md#01M7BF6H5B5Q7V0GB9CFXF1KJ8) |

`mara prime` and the MCP server's instructions deliver the same agent workflow guide when a project is found. Without a project, both deliver only a note on how to initialize one. The guide names only operations, options and tools that the binary has.
