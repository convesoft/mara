---
title: The MCP page does not mention the field resultType
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:34Z
---

With the MCP revision 2026-07-28, each finished tool result of `mara mcp` holds `resultType: "complete"`. A client author who reads [hosts](../docs/hosts.mara.md) does not learn of it, and `grep -rn resultType docs` finds nothing.

The test in `crates/mara/tests/mcp/protocol.rs:113-116` expects the field and removes it before it compares the result with that of the older revisions.

See ADR-RMCP-SERVER and "MCP server" in [hosts](../docs/hosts.mara.md).

Checked: read at `ac3da879`.

- [ ] The section "MCP server" says which revision has the field and what it means
