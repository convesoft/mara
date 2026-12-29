---
title: Accept and frame Mara MCP requests at the pinned protocol versions
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
---

Port initialization, tools/list, JSON-RPC envelope, framing, version choice, cancellation and pending-call bookkeeping. Keep the input loop responsive while a handler is busy. Compare pkg/mcp and pkg/jsonrpc at the pin before accepting a request parser.

Mara items: REQ-CLI-MCP-PARITY, ADR-RMCP-SERVER, ADR-PORT-TOOLS.

Check in disposable projects. Exercise all supported protocol revisions, missing, null and empty-object params on ping and tools/list, invalid IDs, fragmented input, canceled work and recovery. Verify tool schemas with the existing MCP tests once wired. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-MCP. Pinned package versions refuse 2024-11-05 and 2025-03-26. Test both. A JSON-RPC parser rejected null parameters that Rust accepts.

## Result

`mara mcp` serves in both Blood programs over standard input and output. An operation that is not ported answers `unavailable-operation`.

- `dev verify mcp`: 226 of 226 rows, 8 of them controls that must be found.
- `dev verify blood`: 136 of 136. `dev verify blood-cli`: 0 differences. `dev blood check` and `dev checks`: exit 0.

Ruled out: a separate test program with its own C host, which did not run the production entry; the MCP session of the pinned package (ADR-PORT-MCP); providing the steps below the entry, which Blood refuses. Requests sent at once with one ID are compared one after the other, because Rust drops some of their answers by chance.
