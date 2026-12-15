# Agent guidance

## Set up an agent

After [installation](../README.md#install-mara-040), run `./node_modules/.bin/mara prime` at the project root. In an initialized project, the first line is `# Mara workflow`.

For an MCP client, set the server command to the absolute path of the project's `node_modules/.bin/mara`. Pass `mcp`, `--project`, and the absolute project root as separate arguments. Reconnect after initialization, conversion, or an upgrade to refresh the instructions.

Add this line to the project's agent instructions, for example in `AGENTS.md`.

```text
If your context lacks "# Mara workflow", run ./node_modules/.bin/mara prime from the project root before working with Mara. Use ./node_modules/.bin/mara for every Mara command.
```

Without MCP, a session-start hook can supply the guide instead. In a trusted checkout, configure the client to run the following command at the project root and add its standard output to the agent's context.

```sh
./node_modules/.bin/mara prime
```

Start a new session and check for the workflow heading. If the client only logs hook output, keep the instruction line.

## Both versions on one machine

Pin each project's dependency to its own version. Give each project's MCP server a distinct name and use its own executable. Scope the 0.3.0 skill to unconverted projects and remove any user-wide copy.

During [migration](migration.mara.md#steps), keep 0.3.0 clients disconnected. While `.mara/project.toml` remains, they can mistake converted items for narrative and write `:::mara` blocks into the new documents.

## Choose the guide

The CLI and MCP server select the guide at startup. Use `mara schema list` for the project's vocabulary and `mara schema get <name>` for fields and relation targets.

| Starting directory | Guide |
| --- | --- |
| Current project | Find items, author and repair them, link code, and validate |
| No project | Initialize with the default or a named template |
| 0.3.0 project | Convert with `project convert` |

- `mara prime --format json` returns `format_version` 1 and `text`. Other selection errors fail the command. An explicit directory without a project gets the initialization note.
- To select a worktree per tool call, start the server without `--project` and pass `project` on the call. If project selection fails at startup, the server sends no instructions and each call reports the error.

## Requirements

---

<a id="01M7BGRHWB2MGXEY5G41YP8E0G"></a>

### Mara teaches agents its own workflow

| Type | Requirement |
| --- | --- |
| ID | REQ-AGENT-GUIDE |
| Status | Accepted |
| Contributes to | [GOAL-BOUNDED-CONTEXT](product.mara.md#01M7BF6H5B5Q7V0GB9CFXF1KJ8) |

`mara prime` and the MCP server's instructions deliver the same agent workflow guide when a project is found. Without a project, both deliver only a note on how to initialize one. The guide matches the binary's operations, options, tools, accepted item references and JSON responses.
