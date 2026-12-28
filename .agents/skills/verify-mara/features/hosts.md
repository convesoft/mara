# MCP server and daemon

An agent reaches the same operations through `mara mcp`, and a daemon keeps the project loaded between calls. REQ-CLI-MCP-PARITY, REQ-FIRST-CALL-IN-PROCESS, REQ-NEVER-STALE.

## Sub-features

- `mcp-call`, `mcp-refusal`
- `daemon-start`, `daemon-status`, `daemon-stop`

## How to get to it (user POV)

- An MCP client that starts `mara mcp`
- `mara daemon start|status|stop`, or any second command in a project

## Driving it with session

Preconditions: the seed.

- **Daemon.** `r daemon status` prints `The daemon of this build runs as process <pid>` after the seed. `r daemon stop` prints the same process, and `r daemon status` then prints `No daemon of this build runs.`
- **Call a tool.** Write these lines to `$D/in.jsonl` and run `$SESSION mcp "$D" "$D/in.jsonl"`:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"verify-mara","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"item_rename","arguments":{"id-or-mid":"REQ-LOGIN","new-id":"REQ-SIGN-IN"}}}
```

- **Confirm.** The answer with `"id":2` has `"isError":false`, `r get REQ-SIGN-IN` finds the item, and `$SESSION files "$D"` shows the new ID.
- **Refusal.** The same call again answers with `"isError":true` and a code, and the command still exits with 0.

## Gotchas

- Answers can come in another order than the calls. Match them by `id`, and send a call that depends on another in a second run.
- Arguments have the names of the command line, such as `id-or-mid`. `tools/list` gives them.
- A runtime directory with a mode other than 0700 turns the daemon off without an error. `daemon status` gives the reason.
- `daemon start --http` opens a local port. The suite `daemon` covers it, and this map does not.
